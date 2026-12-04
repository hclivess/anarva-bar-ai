"""Parity: our models against the engine's own code.

Each model we keep of an engine rule (play.rs, ground.rs, game.rs) is set against the Recoil function it copies, compiled
from the engine checkout the games run (`ref/recoil`, the tag `git describe` names). The functions are cut out of the
source verbatim (by their signature, to the matching brace) and compiled with g++ beside a small shim that stands in for
the engine around them (float3, the map's water, the RNG); the same cases go to `cargo run --example parity`, and the
answers are compared.

  python -I tools/parity.py            every model
  python -I tools/parity.py speed      one (speed, wind, forecast)

Models and their engine source:
  speed     ground::speed_mod        CMoveMath::{Ground,Hover,Ship}SpeedMod (dirSlopeMod form), MoveDef::GetDepthMod,
                                     the waterDamageCost / noHoverWaterMove lines of MoveDefHandler.cpp, smoothstep
  wind      play::wind_step          EnvResourceHandler::LoadWind, ::Update (Wind.cpp), fed the same random draws
  forecast  game::wind_forecast      the engine's Update run many times from the same reading (Monte Carlo): the mean
                                     of min(strength, cap) over the horizon
Tolerances are tool settings (they decide nothing in a game): float rounding for the copies, the Monte Carlo's own error
(3 standard errors) plus the model's stated resolution for the forecast, and the depth modifier's interpolation between
the whole elmos it is asked at. A FAIL is a model that disagrees with the engine: extend the model (CLAUDE.md).
"""
import math
import os
import re
import subprocess
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ENGINE = os.path.join(ROOT, "ref", "recoil", "rts")
OUT = os.path.join(ROOT, "runs", "parity")
GXX = os.environ.get("GXX", r"C:\msys64\mingw64\bin\g++.exe")


def cut(path, signature):
    """The function whose definition starts with `signature`, to its matching closing brace."""
    src = open(os.path.join(ENGINE, path), encoding="utf-8", errors="replace").read()
    i = src.find(signature)
    if i < 0:
        sys.exit(f"parity: {signature!r} not in {path} (the engine changed: update the cut)")
    j = src.index("{", i)
    depth = 0
    for k in range(j, len(src)):
        depth += {"{": 1, "}": -1}.get(src[k], 0)
        if depth == 0:
            return src[i:k + 1]
    sys.exit(f"parity: unbalanced {signature!r}")


def line_of(path, pattern):
    """One statement of the engine source, verbatim (to its semicolon)."""
    src = open(os.path.join(ENGINE, path), encoding="utf-8", errors="replace").read()
    m = re.search(pattern + r"[^;]*;", src, re.S)
    if not m:
        sys.exit(f"parity: {pattern!r} not in {path}")
    return m.group(0)


SHIM = r"""
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <iostream>
#include <limits>
#include <sstream>
#include <string>
#include <vector>
#define RECOIL_DETAILED_TRACY_ZONE
#define likely(x) (x)
static constexpr int GAME_SPEED = 30;
struct float3 {
    float x = 0, y = 0, z = 0;
    float3() {}
    float3(float a, float b, float c) : x(a), y(b), z(c) {}
    float3 operator+(const float3& o) const { return {x + o.x, y + o.y, z + o.z}; }
    float3 operator-(const float3& o) const { return {x - o.x, y - o.y, z - o.z}; }
    float3 operator*(float f) const { return {x * f, y * f, z * f}; }
    float3& operator*=(float f) { x *= f; y *= f; z *= f; return *this; }
    float3& operator/=(float f) { x /= f; y /= f; z /= f; return *this; }
    float dot(const float3& o) const { return x * o.x + y * o.y + z * o.z; }
    float Length() const { return std::sqrt(x * x + y * y + z * z); }
    // float3.h: LengthNormalize scales when the length passes nrm_eps (1e-12 here: any nonzero float length)
    float LengthNormalize() { float l = Length(); if (l > 1e-12f) (*this) *= (1.0f / l); return l; }
    float LengthNormalize2D() { y = 0.0f; return LengthNormalize(); }
    float3& Normalize2D() { y = 0.0f; LengthNormalize(); return *this; }
    float3& operator+=(const float3& o) { x += o.x; y += o.y; z += o.z; return *this; }
    float SqLength() const { return x * x + y * y + z * z; }
    // float3.h: Normalize is SafeNormalize (no __SUPPORT_SNAN__), by math::isqrt below
    float3& SafeNormalize();
    float3& Normalize() { return SafeNormalize(); }
};
FASTMATH
namespace math { inline float isqrt(float x) { return fastmath::isqrt2_nosse(x); } }
inline float3& float3::SafeNormalize() { const float sql = SqLength(); if (sql > 1e-12f) (*this) *= math::isqrt(sql); return *this; }
// the fields CUnit::GetFlankingDamageBonus reads (Unit.h)
struct CUnit {
    int flankingBonusMode = 0; float3 flankingBonusDir; float flankingBonusMobility = 0, flankingBonusMobilityAdd = 0;
    float flankingBonusAvgDamage = 0, flankingBonusDifDamage = 0; float3 rightdir, updir, frontdir;
    float GetFlankingDamageBonus(const float3& attackDir);
    void UpdateWind(float, float, float) {}  // the wind's per-unit hook (Wind.cpp), unused here
};
static const float3 RgtVector(1, 0, 0), ZeroVector(0, 0, 0);
// SpringMath.h: template mix
template<class T, typename T2> constexpr T mix(const T& v1, const T& v2, const T2& a) { return (v1 + (v2 - v1) * a); }

// the RNG: a list of draws (wind) or a stream (Monte Carlo)
struct Rng {
    std::vector<float> list; size_t at = 0; uint64_t s = 0;
    float NextFloat() {
        if (!list.empty()) return list.at(at++);
        s ^= s << 13; s ^= s >> 7; s ^= s << 17;
        return float(s >> 40) / float(1 << 24);
    }
} gsRNG;
struct { int windChangeReportPeriod = 0; } modInfo;
struct { int frameNum = 0; } gsv, *gs = &gsv;
struct { CUnit* GetUnit(int) { return nullptr; } } unitHandler;

struct MapWater { float damage = 0; };
struct { MapWater water; } mapInfoV, *mapInfo = &mapInfoV;

struct MoveDef {
    enum SpeedModClass { Tank = 0, KBot = 1, Hover = 2, Ship = 3 };
    enum { DEPTHMOD_MIN_HEIGHT = 0, DEPTHMOD_MAX_HEIGHT = 1, DEPTHMOD_MAX_SCALE = 2, DEPTHMOD_QUA_COEFF = 3,
           DEPTHMOD_LIN_COEFF = 4, DEPTHMOD_CON_COEFF = 5, DEPTHMOD_NUM_PARAMS = 6 };
    float maxSlope = 1e9f, depth = 1e9f, slopeMod = 0;
    float depthModParams[DEPTHMOD_NUM_PARAMS];
    float GetDepthMod(float height) const;
};
struct CMoveMath {
    static float waterDamageCost;
    static bool noHoverWaterMove;
    static float GroundSpeedMod(const MoveDef& moveDef, float height, float slope, float dirSlopeMod);
    static float HoverSpeedMod(const MoveDef& moveDef, float height, float slope, float dirSlopeMod);
    static float ShipSpeedMod(const MoveDef& moveDef, float height, float slope, float dirSlopeMod);
};
float CMoveMath::waterDamageCost = 1.0f;
bool CMoveMath::noHoverWaterMove = false;

class EnvResourceHandler {
public:
    static constexpr int WIND_UPDATE_RATE = 15 * GAME_SPEED;
    float curTidalStrength = 0, curWindStrength = 0, minWindStrength = 0, maxWindStrength = 100;
    float3 curWindVec, curWindDir = RgtVector, newWindVec, oldWindVec;
    int windDirTimer = 0;
    std::vector<int> allGeneratorIDs, newGeneratorIDs;
    float GetAverageWindStrength() const { return ((minWindStrength + maxWindStrength) * 0.5f); }
    void LoadWind(float minStrength, float maxStrength);
    void Update();
};
"""


def build():
    os.makedirs(OUT, exist_ok=True)
    mm = "Sim/MoveTypes/MoveMath/"
    fns = [
        cut("System/SpringMath.cpp", "float smoothstep(const float edge0, const float edge1, const float value)"),
        cut("Sim/MoveTypes/MoveDefHandler.cpp", "float MoveDef::GetDepthMod(float height) const"),
        cut(mm + "GroundMoveMath.cpp", "float CMoveMath::GroundSpeedMod(const MoveDef& moveDef, float height, float slope, float dirSlopeMod)"),
        cut(mm + "HoverMoveMath.cpp", "float CMoveMath::HoverSpeedMod(const MoveDef& moveDef, float height, float slope, float dirSlopeMod)"),
        cut(mm + "ShipMoveMath.cpp", "float CMoveMath::ShipSpeedMod(const MoveDef& moveDef, float height, float slope, float dirSlopeMod)"),
        cut("Sim/Misc/Wind.cpp", "void EnvResourceHandler::LoadWind(float minStrength, float maxStrength)"),
        cut("Sim/Misc/Wind.cpp", "void EnvResourceHandler::Update()"),
        cut("Sim/Units/Unit.cpp", "float CUnit::GetFlankingDamageBonus(const float3& attackDir)"),
    ]
    consts = "\n".join(
        line_of("Sim/MoveTypes/MoveDefHandler.cpp", rf"static constexpr float {n}") for n in
        ("MAX_ALLOWED_WATER_DAMAGE_GMM", "MAX_ALLOWED_WATER_DAMAGE_HMM"))
    water = "\n".join((
        line_of("Sim/MoveTypes/MoveDefHandler.cpp", r"CMoveMath::noHoverWaterMove ="),
        line_of("Sim/MoveTypes/MoveDefHandler.cpp", r"CMoveMath::waterDamageCost =")))
    main = r"""
float smoothstep(const float edge0, const float edge1, const float value);
static void set_water(float dmg) {
    mapInfo->water.damage = dmg;
    WATER
}
int main() {
    std::string line;
    std::cout.precision(9);
    while (std::getline(std::cin, line)) {
        std::istringstream in(line);
        std::string model; in >> model;
        if (model == "speed") {
            // class slopeMod slope gx gz depth dx dz terrain water_dmg minWater p0..p5
            int cls; float slopeMod, slope, gx, gz, depth, dx, dz, terrain, dmg, minWater; MoveDef md;
            in >> cls >> slopeMod >> slope >> gx >> gz >> depth >> dx >> dz >> terrain >> dmg >> minWater;
            for (float& p : md.depthModParams) in >> p;
            md.slopeMod = slopeMod;
            if (cls == MoveDef::Ship) md.depth = minWater;
            set_water(dmg);
            // ReadMap: centerNormals2D = the face normal's xz, Normalize2D; a plane rising by (gx, gz) has normal (-gx, 1, -gz)
            float3 n(-gx, 1.0f, -gz); n.Normalize2D();
            float3 dir(dx, 0.0f, dz);
            const float dirSlopeMod = -dir.dot(n);  // MoveMath.cpp GetPosSpeedMod
            const float height = depth > 0.0f ? -depth : 1.0f;
            float v = 0;
            // MoveMath.cpp GetPosSpeedMod: the class's rule x the terrain type's speed for the class
            switch (cls) {
                case MoveDef::Tank: case MoveDef::KBot: v = CMoveMath::GroundSpeedMod(md, height, slope, dirSlopeMod); break;
                case MoveDef::Hover: v = CMoveMath::HoverSpeedMod(md, height, slope, dirSlopeMod); break;
                case MoveDef::Ship: v = CMoveMath::ShipSpeedMod(md, height, slope, dirSlopeMod); break;
            }
            std::cout << v * terrain << "\n";
        } else if (model == "depthmod") {
            // p0..p5 n: GetDepthMod at heights 0, -1, ..., -n (what the brain asks per move type)
            MoveDef md; for (float& p : md.depthModParams) in >> p; int n; in >> n;
            for (int k = 0; k <= n; k++) std::cout << md.GetDepthMod(0.0f - float(k)) << (k < n ? " " : "\n");
        } else if (model == "wind") {
            // lo hi frames | draws
            float lo, hi; int frames; std::string bar; in >> lo >> hi >> frames >> bar;
            gsRNG.list.clear(); gsRNG.at = 0; float r; while (in >> r) gsRNG.list.push_back(r);
            EnvResourceHandler e; e.LoadWind(lo, hi);
            for (int f = 0; f < frames; f++) { e.Update(); std::cout << e.curWindStrength << (f + 1 < frames ? " " : "\n"); }
        } else if (model == "flank") {
            // mode dx dy dz min max add | per hit: slows ax ay az rx ry rz ux uy uz fx fy fz (the shooter's offset, the axes)
            CUnit u; float mn, mx; std::string bar;
            in >> u.flankingBonusMode >> u.flankingBonusDir.x >> u.flankingBonusDir.y >> u.flankingBonusDir.z >> mn >> mx
               >> u.flankingBonusMobilityAdd >> bar;
            // Unit.cpp PreInit
            u.flankingBonusMobility = u.flankingBonusMobilityAdd * 1000;
            u.flankingBonusAvgDamage = (mx + mn) * 0.5f; u.flankingBonusDifDamage = (mx - mn) * 0.5f;
            int slows; bool first = true;
            while (in >> slows) {
                float3 a; in >> a.x >> a.y >> a.z >> u.rightdir.x >> u.rightdir.y >> u.rightdir.z >> u.updir.x >> u.updir.y
                    >> u.updir.z >> u.frontdir.x >> u.frontdir.y >> u.frontdir.z;
                for (int k = 0; k < slows; k++) u.flankingBonusMobility += u.flankingBonusMobilityAdd;  // SlowUpdate
                std::cout << (first ? "" : " ") << u.GetFlankingDamageBonus(a.SafeNormalize());  // DoDamage
                first = false;
            }
            std::cout << "\n";
        } else if (model == "mc") {
            // lo hi r0 steps cap runs seed: the mean over the horizon of min(strength, cap), and its standard error
            float lo, hi, r0, cap; int steps, runs; uint64_t seed; std::string caps;
            in >> lo >> hi >> r0 >> steps >> caps >> runs >> seed;
            cap = caps == "inf" ? std::numeric_limits<float>::infinity() : std::stof(caps);
            gsRNG.list.clear(); gsRNG.s = seed;
            double sum = 0, sq = 0;
            for (int i = 0; i < runs; i++) {
                EnvResourceHandler e; e.minWindStrength = lo; e.maxWindStrength = hi;
                e.curWindVec = float3(r0, 0.0f, 0.0f); e.windDirTimer = 0;
                double m = 0; const int frames = steps * EnvResourceHandler::WIND_UPDATE_RATE;
                for (int f = 0; f < frames; f++) { e.Update(); m += std::min(e.curWindStrength, cap); }
                m /= frames; sum += m; sq += m * m;
            }
            double mean = sum / runs;
            std::cout << mean << " " << std::sqrt(std::max(0.0, sq / runs - mean * mean) / runs) << "\n";
        }
    }
}
""".replace("WATER", water)
    fm = open(os.path.join(ENGINE, "System/FastMath.h"), encoding="utf-8").read()
    i = fm.index("inline float isqrt2_nosse(float x)")
    fastmath = "namespace fastmath {\n" + fm[i:fm.index("\n\t}", i) + 3] + "\n}"
    src = SHIM.replace("FASTMATH", fastmath) + consts + "\n" + "\n\n".join(fns) + main
    cpp = os.path.join(OUT, "engine.cpp")
    open(cpp, "w", encoding="utf-8").write(src)
    exe = os.path.join(OUT, "engine.exe")
    r = subprocess.run([GXX, "-O2", "-std=c++17", "-ffp-contract=off", cpp, "-o", exe], capture_output=True, text=True,
                       env=dict(os.environ, PATH=os.path.dirname(GXX) + os.pathsep + os.environ.get("PATH", "")))
    if r.returncode:
        sys.exit("parity: the engine code didn't compile:\n" + r.stderr[-3000:])
    return exe


def run(exe, lines):
    env = dict(os.environ, PATH=os.path.dirname(GXX) + os.pathsep + os.environ.get("PATH", ""))
    r = subprocess.run([exe], input="\n".join(lines) + "\n", capture_output=True, text=True, env=env)
    if r.returncode:
        sys.exit(f"parity: {exe} failed: {r.stderr[-2000:]}")
    return r.stdout.splitlines()


def ours(lines):
    r = subprocess.run(["cargo", "run", "-q", "--release", "--target-dir", "target/tools3", "--example", "parity"],
                       cwd=os.path.join(ROOT, "core-rs"), input="\n".join(lines) + "\n", capture_output=True, text=True)
    if r.returncode:
        sys.exit("parity: the parity example failed:\n" + r.stderr[-3000:])
    return r.stdout.splitlines()


def report(name, rows, tol_note):
    bad = [r for r in rows if not r[3]]
    worst = max(rows, key=lambda r: r[2])
    print(f"{name:9s} {len(rows):5d} cases  worst |diff| {worst[2]:.3g} ({worst[0]})  {tol_note}  "
          + ("PASS" if not bad else f"FAIL {len(bad)}"))
    for r in bad[:8]:
        print(f"    {r[0]}: engine {r[1][0]} ours {r[1][1]}")
    return not bad


def speed(exe):
    # BAR's move defs: depth modifiers default (linear 0.1) and a quadratic one; the grid of ground every class meets
    params = [(0, 3.4e38, 3.4e38, 0, 0.1, 1), (2, 40, 5, 0.002, 0.05, 1)]
    cases = []
    for cls in (0, 1, 2, 3):
        for p in params:
            for slope in (0.0, 0.05, 0.3):
                for (gx, gz) in ((0.0, 0.0), (0.6, 0.0), (0.3, -0.4)):
                    for (dx, dz) in ((1.0, 0.0), (0.0, -1.0), (-0.6, 0.8)):
                        for depth in (0.0, 3.0, 7.5, 30.0):
                            for terrain in (1.0, 0.6):
                                for dmg in (0.0, 2.5, 1e3, 1e4):
                                    if cls == 3 and depth <= 0:
                                        continue  # a ship on land: `stands` refuses it
                                    cases.append((cls, 4.0, slope, gx, gz, depth, dx, dz, terrain, dmg, 0.0, p))
    tables = {}
    for p in params:
        tables[p] = run(exe, [f"depthmod {' '.join(map(str, p))} 40"])[0]
    eng = run(exe, [f"speed {' '.join(map(str, c[:11]))} {' '.join(map(str, c[11]))}" for c in cases])
    our = ours([f"speed {c[0]} {c[1]} {c[2]} {c[3]} {c[4]} {c[5]} {c[6]} {c[7]} {c[8]} {c[9]} | "
                + (tables[c[11]] if c[0] in (0, 1) else "") for c in cases])
    rows = []
    for c, e, o in zip(cases, eng, our):
        e, o = float(e), float(o)
        d = abs(e - o)
        # whole-elmo depths are the engine's own answers; between them the table is interpolated (stated in speed_mod)
        tol = 1e-5 if c[5] == int(c[5]) else 0.01 * max(abs(e), 1e-6)
        rows.append((f"class {c[0]} slope {c[2]} grad {c[3]},{c[4]} dir {c[6]},{c[7]} depth {c[5]} terrain {c[8]} "
                     f"dmg {c[9]} depthmod {c[11][3:]}", (e, o), d, d <= tol))
    return report("speed", rows, "tol 1e-5 (1% between whole elmos)")


def wind(exe):
    rows = []
    for k, (lo, hi) in enumerate(((0.0, 25.0), (1.0, 19.0), (5.0, 5.0), (0.0, 0.0))):
        s = 0x9E3779B97F4A7C15 ^ (k + 1)
        draws = []
        for _ in range(4000):
            s ^= (s << 13) & (2 ** 64 - 1)
            s ^= s >> 7
            s ^= (s << 17) & (2 ** 64 - 1)
            draws.append((s >> 40) / float(1 << 24))
        frames = 30 * 15 * 8 + 1
        line = f"wind {lo} {hi} {frames} | " + " ".join(repr(d) for d in draws)
        e = run(exe, [line])[0].split()
        o = ours([line])[0].split()
        # a map with no wind: the engine keeps its strength (0), ours reports none (0)
        n = min(len(e), len(o)) if hi > 0 else 0
        d = max((abs(float(a) - float(b)) for a, b in zip(e[:n], o[:n])), default=0.0)
        rows.append((f"wind {lo}-{hi}, {n} frames", (e[-1] if e else "", o[-1] if o else ""), d, d <= 1e-4 and (hi <= 0 or n == frames)))
    return report("wind", rows, "tol 1e-4 per frame")


def forecast(exe):
    rows = []
    runs = 4000
    for (lo, hi) in ((0.0, 25.0), (1.0, 19.0)):
        for r0 in (lo, (lo + hi) / 2, hi * 0.9):
            for steps in (1, 4, 12):
                for cap in ("inf", "12"):
                    mean, se = map(float, run(exe, [f"mc {lo} {hi} {r0} {steps} {cap} {runs} {1 + steps}"])[0].split())
                    o = float(ours([f"forecast {lo} {hi} {r0} {steps} {cap}"])[0])
                    d = abs(mean - o)
                    # the Monte Carlo's own error, and the model's resolution: half-unit bins (game.rs wind_chain)
                    tol = 3 * se + 0.25
                    rows.append((f"wind {lo}-{hi} from {r0} over {steps}x15 s cap {cap}", (f"{mean:.3f}±{se:.3f}", f"{o:.3f}"), d, d <= tol))
    return report("forecast", rows, "tol 3 s.e. + half a bin (0.25)")


def flank(exe):
    import math
    rows = []
    st = [0x2545F4914F6CDD1D]

    def rnd():
        x = st[0]
        x ^= (x << 13) & (2 ** 64 - 1)
        x ^= x >> 7
        x ^= (x << 17) & (2 ** 64 - 1)
        st[0] = x
        return (x >> 40) / float(1 << 24)
    # BAR's (modrules: mode 1, 1x-2x, the def default mobility 0.01), every mode, a fixed side, a zero shooter offset
    cases = [(1, (0, 0, 1), 1, 2, 0.01), (2, (0, 0, 1), 1, 2, 0.01), (3, (0, 0, 1), 1, 2, 0.01),
             (1, (1, 0, 0), 0.5, 3, 0.05), (2, (0, 1, 0), 1, 2, 0), (0, (0, 0, 1), 1, 2, 0.01)]
    for mode, d, mn, mx, add in cases:
        hits = []
        for k in range(200):
            a = [rnd() * 2 - 1, rnd() * 0.4 - 0.2, rnd() * 2 - 1] if k % 50 else [0.0, 0.0, 0.0]
            h = rnd() * 2 * math.pi
            f = [math.sin(h), 0.0, math.cos(h)]
            hits.append([int(rnd() * 40)] + a + [-f[2], 0.0, f[0]] + [0.0, 1.0, 0.0] + f)
        line = f"flank {mode} {d[0]} {d[1]} {d[2]} {mn} {mx} {add} | " + " ".join(str(h[0]) + " " + " ".join(repr(float(v)) for v in h[1:]) for h in hits)
        e = run(exe, [line])[0].split()
        o = ours([line])[0].split()
        n = min(len(e), len(o))
        dd = max((abs(float(x) - float(y)) for x, y in zip(e, o)), default=0.0)
        rows.append((f"mode {mode} dir {d} {mn}-{mx}x add {add}, {n} hits", (e[-1], o[-1]), dd, dd <= 1e-5 and n == len(hits)))
    return report("flank", rows, "tol 1e-5 per hit")


def main():
    tag = subprocess.run(["git", "-C", os.path.join(ROOT, "ref", "recoil"), "describe", "--tags", "--always"],
                         capture_output=True, text=True).stdout.strip()
    print(f"engine source: ref/recoil {tag}")
    exe = build()
    want = sys.argv[1:] or ["speed", "wind", "forecast", "flank"]
    ok = all([{"speed": speed, "wind": wind, "forecast": forecast, "flank": flank}[w](exe) for w in want])
    print("PASS" if ok else "FAIL")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
