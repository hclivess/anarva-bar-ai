//! Our models' answers to the cases `tools/parity.py` sets the engine's own code (Recoil, `ref/recoil`), one per line
//! on stdin, the first word the model:
//!   speed    class slope_mod slope gx gz depth dx dz terrain water_dmg | depth_mod...   -> `ground::speed_mod`
//!   wind     lo hi frames | rand...                                                     -> `play::wind_step` per frame
//!   forecast lo hi r0 steps cap                                                         -> `game::wind_forecast`
//!   flank    mode dx dy dz min max add | (slows ax ay az right.. up.. front..)...         -> `flank::Flank::hit` per hit
//! The script compiles the engine's functions beside a shim, runs both and sets them side by side.
use SkirmishAI::brain::ground::{speed_mod, Mover};
use SkirmishAI::flank::{normalize, Flank, FlankDef};
use SkirmishAI::game::{wind_bin, wind_chain, wind_forecast};
use SkirmishAI::play::{wind_step, WindWalk};
use std::io::BufRead;

fn f(s: &str) -> f32 {
    s.parse().unwrap_or_else(|_| panic!("number: {s}"))
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = String::new();
    for line in stdin.lock().lines() {
        let line = line.expect("line");
        let (head, tail) = line.split_once('|').unwrap_or((&line, ""));
        let w: Vec<&str> = head.split_whitespace().collect();
        let rest: Vec<f32> = tail.split_whitespace().map(f).collect();
        let Some(&model) = w.first() else { continue };
        let a: Vec<f32> = w[1..].iter().map(|s| f(s)).collect();
        match model {
            "speed" => {
                let m = Mover { class: a[0] as i32, slope_mod: a[1], depth_mod: rest, ..Default::default() };
                let v = speed_mod(&m, a[2], (a[3], a[4]), a[5], (a[6], a[7]), a[8], a[9]);
                out.push_str(&format!("{v}\n"));
            }
            "wind" => {
                let (lo, hi, frames) = (a[0], a[1], a[2] as usize);
                // the engine's start (`LoadWind`): the first draws' direction at the mean strength
                let mut r = rest.into_iter();
                let mut next = || r.next().expect("rand");
                let (mut x, mut z, mut l) = (0.0f32, 0.0f32, 0.0f32);
                while l == 0.0 {
                    x = next();
                    z = next();
                    l = (x * x + z * z).sqrt();
                }
                let s = (lo.min(hi) + lo.max(hi)) / 2.0;
                let mut ww = WindWalk { vec: [x / l * s, z / l * s], ..Default::default() };
                ww.old = ww.vec;
                let v: Vec<String> =
                    (0..frames).map(|_| format!("{}", wind_step((lo, hi), &mut ww, &mut next).unwrap_or(0.0))).collect();
                out.push_str(&v.join(" "));
                out.push('\n');
            }
            "forecast" => {
                let (lo, hi, r0, steps, cap) = (a[0], a[1], a[2], a[3] as usize, a[4]);
                let chain = wind_chain((lo, hi), 2.0);
                let bin = wind_bin((lo, hi), chain.step.len(), r0);
                out.push_str(&format!("{}\n", wind_forecast(&chain, (lo, hi), bin, steps, cap)));
            }
            "flank" => {
                let fd = FlankDef { mode: a[0] as i32, dir: [a[1], a[2], a[3]], min: a[4], max: a[5], add: a[6] };
                let mut fl = Flank::new(&fd);
                let v: Vec<String> = rest
                    .chunks(13)
                    .map(|h| {
                        for _ in 0..h[0] as usize {
                            fl.slow(&fd);
                        }
                        let adir = normalize([h[1], h[2], h[3]]);
                        format!("{}", fl.hit(&fd, adir, [[h[4], h[5], h[6]], [h[7], h[8], h[9]], [h[10], h[11], h[12]]]))
                    })
                    .collect();
                out.push_str(&v.join(" "));
                out.push('\n');
            }
            _ => panic!("model {model}"),
        }
    }
    print!("{out}");
}
