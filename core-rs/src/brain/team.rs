//! What our allied Anarvās tell each other, the metal and energy they send each other, and the constructors one team's
//! advanced lab builds for the others.
//!
//! Owner, 2026-12-25: "learn to share t2 lab and share advanced constructors, cooperate". In v1a97 one of our four teams
//! stood at 0-9 metal from 13:00 to 16:00 while the other three held 507-970 each, and 4,638 metal was thrown away.
use super::*;

/// What a team lacks, as its own forecast reads it: the metal and energy a second its jobs miss from `frame` on, what one
/// more of each is worth to it, and the room in its stores. Its allies' AIs run in this process and read it.
#[derive(Clone, Debug, Default)]
pub struct Need {
    ally: i32,
    team: i32,
    frame: i32,
    price: [f32; 2],
    gap: [Vec<f32>; 2],
    room: [f32; 2],
    /// what allies have sent it since
    sent: [f32; 2],
    /// the energy a second its idle metal needs to be spent (`energy_wanted`), and the store it is paid into
    wants_e: f32,
    e_sto: f32,
    /// the metal of its army, and of what it can still make before theirs is here (`can_make`)
    holds: f32,
    /// its metal a second
    m_inc: f32,
    /// the energy a second it sends each ally until it says otherwise (`streams`)
    gives: Vec<(i32, f32)>,
}

crate::books! {
    /// The units the goals of our AIs took: ally side, team, frame, unit (`claim`)
    static CLAIMS: std::cell::RefCell<Vec<(i32, i32, i32, i32)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Who of theirs hit a building of each side's, and what they took (`building_hit`)
    static HITTERS: std::cell::RefCell<Vec<(i32, army::Hitters)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Each player's part in its side, and when each side last decided them: ally side, frame (`part`)
    static PARTS: std::cell::RefCell<(Vec<Part>, Vec<(i32, i32)>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
    /// Which of our players leads its side's attack: ally side, team, frame it last said so (`leads_attack`)
    static ATTACK: std::cell::RefCell<Vec<(i32, i32, i32)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The last need of each of our AIs. The engine calls them all from its simulation thread
    static NEEDS: std::cell::RefCell<Vec<Need>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The hunters each of our AIs has on raiders met in a fight (`hunters_on`): ally side, team, frame, the rows
    static ON: std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The raiders each of our AIs hunts: ally side, team, frame told, their ids
    static HUNTS: std::cell::RefCell<Vec<(i32, i32, i32, Vec<i32>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The metal spots the builders of our AIs are sent to
    static TRIPS: std::cell::RefCell<Vec<SpotTrip>> = const { std::cell::RefCell::new(Vec::new()) };
    /// what each side's builders walked and lost on the way (`walks`): one entry a side for the ground, one for the air
    static WALKS: std::cell::RefCell<Vec<Walks>> = const { std::cell::RefCell::new(Vec::new()) };
    /// how long each side's builders lived on their jobs (`Fates`): ally, the record of all its teams
    static FATES: std::cell::RefCell<Vec<(i32, Fates)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// what each kind of fighter of a side did with each kind of theirs, all its players' together (`traded`): (ally, ours, theirs or -1
    /// for a killer never seen), (destroyed, lost)
    static TRADES: std::cell::RefCell<std::collections::BTreeMap<(i32, i32, i32), (f32, f32)>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
    /// what each side's own raids were weighed at and what they did (`raid_ended`): ally, the sums of all its teams
    static SENT_RAIDS: std::cell::RefCell<Vec<(i32, [f32; 4])>> = const { std::cell::RefCell::new(Vec::new()) };
    /// what aircraft took of each side: ally, the worth of all that fell to them first (`air_fell`)
    static AIR_TOOK: std::cell::RefCell<Vec<(i32, [f32; 4])>> = const { std::cell::RefCell::new(Vec::new()) };
    /// each party that ended, by side (`raid_each`)
    static EACH_RAID: std::cell::RefCell<Vec<(i32, [f32; 6])>> = const { std::cell::RefCell::new(Vec::new()) };
    /// and its scouts' looks the same way (`scout_ended`)
    static SENT_SCOUTS: std::cell::RefCell<Vec<(i32, [f32; 4])>> = const { std::cell::RefCell::new(Vec::new()) };
    /// what raids took of each team's buildings (`est::hold::Raids::sums`): ally, team, the sums
    static RAIDS: std::cell::RefCell<Vec<(i32, i32, [f64; crate::brain::est::hold::SUMS])>> = const { std::cell::RefCell::new(Vec::new()) };
    /// where each team's fighters stand, as last told: (ally, team, frame, kind/x/z/count of each clump in a row)
    static FIGHTERS: std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// each team's front and who holds it, as last told: (ally, team, frame, `front_row`)
    static FRONTS: std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// each team's fighters its allies may call to a hunt, as last told: (ally, team, frame, rows of `FREE_ROW`)
    static FREE: std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// the allied fighters each team's hunts call, as last told: (ally, team, frame, rows of `CALL_ROW`)
    static CALLS: std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// where each team's fighters are ordered, as last told: (ally, team, frame, rows of `AIM_ROW`)
    static AIMS: std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// each team's looks, scout under way and scouts lost, as last told: (ally, team, frame, rows of `SCOUT_ROW`)
    static SCOUTS: std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The labs of each of our AIs, as last told
    static LABS: std::cell::RefCell<Vec<AllyLab>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The constructors our AIs asked an ally's lab for and have not got yet
    static ORDERS: std::cell::RefCell<Vec<Order>> = const { std::cell::RefCell::new(Vec::new()) };
    /// What each of our AIs would order of an ally's lab of the tier above, had an ally one
    static WISHES: std::cell::RefCell<Vec<Wish>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The constructors a team would order of a lab of the tier above its own, no ally having one yet
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wish {
    pub ally: i32,
    pub team: i32,
    pub frame: i32,
    /// what they gain that team over their cost, at metal's face value, and the metal they take of a lab's time
    pub worth: f32,
    pub metal: f32,
}

/// Tells our allies what `w.team` would order. What it told last is over
fn wish(w: Wish) {
    WISHES.with(|v| {
        let mut v = v.borrow_mut();
        v.retain(|x| (x.ally, x.team) != (w.ally, w.team) && x.frame <= w.frame);
        v.push(w);
    });
}

/// What `team`'s allies would order of a lab of the tier above as numbers, two a team: the worth and the metal. One told
/// longer ago than two decision rounds is a team's that died
pub fn wishes(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    WISHES.with(|v| {
        v.borrow()
            .iter()
            .filter(|x| x.ally == ally && x.team != team && x.frame <= frame && frame - x.frame <= 2 * army::REDECIDE_FRAMES)
            .flat_map(|x| [f64::from(x.worth), f64::from(x.metal)])
            .collect()
    })
}

/// What a lab gains our allies by the constructors they `wish` for (worth, metal), in the metal of lab time (`room`) our
/// own metal leaves it: the ones worth the most for that time first, the last in part. Past that room they take the place
/// of what we would make there ourselves (`ours`: what it gains us over our other labs, and its metal), as far as they are
/// worth more a metal than that: they pay for theirs, and our metal goes back to our labs. Given only the time left over,
/// three allies' constructors counted for nothing whenever our own metal filled the lab: v1a112 (4v4, Angel Crossing) T0
/// 8:24 `free=14.4 disp=4.8 dm=19.2 asked=0`, our own output worth 0.34 a metal and theirs 1.2 to 5.6, and no team ordered
/// an advanced lab before 16:22
pub fn wished(wish: &[(f32, f32)], room: f32, ours: (f32, f32)) -> f32 {
    let mut by: Vec<(f32, f32)> = wish.iter().copied().filter(|w| w.0 > 0.0 && w.1 > 0.0).collect();
    by.sort_by(|a, b| (b.0 / b.1).total_cmp(&(a.0 / a.1)));
    let mut room = room.max(0.0);
    let mut held = ours.1.max(0.0);
    let each = if held > 0.0 { (ours.0 / held).max(0.0) } else { 0.0 };
    let mut sum = 0.0;
    for (worth, metal) in by {
        let left = metal.min(room);
        room -= left;
        let over = if worth / metal > each { (metal - left).min(held) } else { 0.0 };
        held -= over;
        sum += worth * (left + over) / metal - each * over;
    }
    sum
}

/// A wish (worth over its cost, metal) once only `share` of the time it was told for is left: what its constructors bring in
/// shrinks with the time, what they cost doesn't. Discounted whole by the delay, a wish stayed worth something however late the
/// lab: v1a217's T3, on 5 metal a second, read `asked=7162` for an Advanced Aircraft Plant told to stand in 775 s of the
/// 1,065 s ahead, put 2,900 metal into it from 4:55 to 13:45, and no extractor was ever upgraded by it (lost at 22:07)
pub fn wish_later((worth, metal): (f32, f32), share: f32) -> (f32, f32) {
    ((worth + metal) * share.clamp(0.0, 1.0) - metal, metal)
}

/// An order's debt as a job: its key as `priorities` ranks one (worth per metal, its cost counted, over the share still to
/// pay), and the metal and energy it draws a second to be paid when the lab's told wait is over, one decision round at least
pub fn debt(o: &Order, left: [f32; 2], price: [f32; 2], frame: i32) -> (f32, [f32; 2]) {
    let share = (0..2).map(|r| left[r] / price[r].max(1.0)).fold(0.0, f32::max).clamp(f32::EPSILON, 1.0);
    let secs = (o.wait - (frame - o.frame) as f32 / FPS).max(army::REDECIDE_FRAMES as f32 / FPS);
    ((1.0 + o.worth) / share, [left[0] / secs, left[1] / secs])
}

/// What a debt to a lab still being built draws a second: all the budget has over once the work ranked above it (`above`)
/// is paid, no more than the debt (`left`) within one decision round, and no less than its even share over the told wait
/// (`draw`, `debt`). The told wait is the pace of the builders on the frame, and paid evenly over it the metal only ever
/// fed those: v1a147's shared lab stood 385 s at one constructor's pace, its team's store at 0-23 metal and half the build
/// power idle, while three allies paid 109-215 metal a minute. v1a151's, paid 400-504 a minute, had metal in store, took
/// 36 helps and stood in 195 s. A debt to a lab that stands is spread as before: its queue sets the time, not our metal
pub fn paid_sooner(draw: [f32; 2], left: [f32; 2], above: [f32; 2], budget: [f32; 2]) -> [f32; 2] {
    let round = army::REDECIDE_FRAMES as f32 / FPS;
    std::array::from_fn(|r| draw[r].max((budget[r] - above[r]).min(left[r] / round)))
}

/// A lab as its team tells it to its allies
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AllyLab {
    pub ally: i32,
    pub team: i32,
    pub frame: i32,
    /// its unit id, 0 while a builder is only on its way to it or at its frame
    pub lab: i32,
    pub def: i32,
    pub at: Vec3,
    /// the seconds until it can begin one more unit: what it makes and has queued, or until it stands
    pub wait: f32,
    /// the team it builds a constructor for, -1 for its own
    pub making: i32,
    /// the room in its team's stores, metal and energy: a payment past it is lost
    pub room: [f32; 2],
}

/// A constructor one team asks another's lab for
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub ally: i32,
    pub buyer: i32,
    pub holder: i32,
    /// 0 while its lab is still being built: whichever lab of the holder's makes `def` takes it
    pub lab: i32,
    pub def: i32,
    /// what it gains the buyer over its cost, at metal's face value: the scale the lab's own picks are weighed on
    pub worth: f32,
    pub frame: i32,
    /// the seconds its lab told us it would take to begin it, as we asked (the buyer's own note)
    pub wait: f32,
    /// the lab has begun it: it is waited for until it comes or its lab is lost (the buyer's own note)
    pub begun: bool,
    /// what the buyer has yet to pay of it, metal and energy, and what it pays a second now (`tell_debt`)
    pub left: [f32; 2],
    pub pays: [f32; 2],
}

/// What a lab's yard works at: its build power, and the metal and energy a second its own team has for its next unit
#[derive(Clone, Copy, Debug)]
pub struct Yard {
    pub power: f32,
    pub has: [f32; 2],
}

impl Yard {
    /// The seconds a unit of `build_time` keeps the yard, `left` of its price still to come at our own rates and at what
    /// an ally `pays` a second
    pub fn secs(&self, build_time: f32, left: [f32; 2], pays: [f32; 2]) -> f32 {
        (0..2)
            .map(|r| left[r] / (self.has[r] + pays[r]).max(f32::EPSILON))
            .fold(build_time / self.power.max(f32::EPSILON), f32::max)
            .max(1.0 / FPS)
    }
}

/// Tells our allies which labs `team` has. Its last list is over
pub fn labs_are(ally: i32, team: i32, frame: i32, labs: Vec<AllyLab>) {
    LABS.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|x| (x.ally, x.team) != (ally, team) && x.frame <= frame);
        l.extend(labs);
    });
}

/// The labs of `team`'s allies as numbers, ten a lab. The wait of one still to come is what is left of the time told, below
/// 0 once it is over: whether it still comes is for whoever reads it to see (`coming_in`)
pub fn labs(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    LABS.with(|l| {
        l.borrow()
            .iter()
            .filter(|x| x.ally == ally && x.team != team && x.frame <= frame)
            .flat_map(|x| {
                let wait = if x.lab == 0 { x.wait - (frame - x.frame) as f32 / FPS } else { x.wait };
                let n = [x.at.x, x.at.y, x.at.z, wait, x.making as f32, x.room[0], x.room[1]];
                [x.team, x.lab, x.def].map(f64::from).into_iter().chain(n.map(f64::from))
            })
            .collect()
    })
}

/// The seconds until an ally's coming lab stands, `told` of them left by its team's word, `up` its frame as we see it; `None`
/// when it is not coming: the time told is over and no frame of it rises, its builder died with its team or was turned
/// away. A team tells its labs only when it has something to decide. In v1a135 (4v4, Pinewood) team 3's builders were all at
/// its Advanced Bot Lab from 6:40, its last word was 63 s at full pace, and at 7:43 the lab was struck off with most of it
/// up: teams 1 and 0 began advanced labs of their own at 7:57 and 8:01, the allies' orders went to those, neither ever
/// stood, and team 3's lab, done at 8:53 with no order, built two Telchines
pub fn coming_in(told: f32, up: Option<&crate::world::AllyFrame>) -> Option<f32> {
    up.and_then(crate::world::AllyFrame::left).or((told >= 0.0).then_some(told))
}

/// Asks an ally's lab for a constructor; a team has one order open at a time
fn ask_for(o: Order) {
    ORDERS.with(|v| {
        let mut v = v.borrow_mut();
        v.retain(|x| (x.ally, x.buyer) != (o.ally, o.buyer) && x.frame <= o.frame);
        v.push(o);
    });
}

/// The order of `buyer` is over: delivered, or taken back
fn order_over(ally: i32, buyer: i32) {
    ORDERS.with(|v| v.borrow_mut().retain(|x| (x.ally, x.buyer) != (ally, buyer)));
}

/// What `buyer` has yet to pay of its order and what it pays a second now, told with the order (`orders`)
fn debt_is(ally: i32, buyer: i32, left: [f32; 2], pays: [f32; 2]) {
    ORDERS.with(|v| {
        for x in v.borrow_mut().iter_mut().filter(|x| (x.ally, x.buyer) == (ally, buyer)) {
            (x.left, x.pays) = (left, pays);
        }
    });
}

/// What `team`'s allies ask of its labs as numbers, eight an order: the buyer, the lab, the constructor and its worth, then
/// the metal and energy left to pay and paid a second
pub fn orders(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    ORDERS.with(|v| {
        v.borrow()
            .iter()
            .filter(|x| x.ally == ally && x.holder == team && x.frame <= frame)
            .flat_map(|x| {
                let n = [x.worth, x.left[0], x.left[1], x.pays[0], x.pays[1]];
                [x.buyer, x.lab, x.def].map(f64::from).into_iter().chain(n.map(f64::from))
            })
            .collect()
    })
}

/// Whose constructor is in a lab's yard, and the orders left to choose from for the unit behind it: all but that ally's.
/// `given` is what the lab was given for allies, `yard` the kind in its yard now: a unit chosen and never begun is no
/// claim. Until v1a131 the unit behind an ally's was always the lab's own: team 3's queued a Sumo at 10 a second over
/// team 1's Advanced Construction Vehicle at 172 (f=28156), and a Twitcher at 5 over one at 416 (f=32760)
pub fn behind(orders: &[Order], given: &[(i32, i32)], yard: Option<i32>) -> (Vec<(i32, i32)>, Vec<Order>) {
    let making: Vec<_> = given.iter().take(1).filter(|x| Some(x.1) == yard).copied().collect();
    let open = orders.iter().filter(|o| making.iter().all(|m| m.0 != o.buyer)).copied().collect();
    (making, open)
}

/// The order lab `lab` takes before its own best pick, which brings `own` a second in the yard: the ally's constructor that
/// brings the most a second (`pace`), where that is more than what the lab would build for its own team. So a team that needs its next tank more keeps
/// building tanks, and one whose lab has nothing better to do builds the whole side's constructors.
/// One asked for before the lab stood is any lab's that makes it (`options`): v1a106's shared Advanced Vehicle Plant had
/// no order when it stood, was idle 16 frames later and began a jammer worth less than nothing; the first ally asked 42
/// frames after it stood and waited 68 s behind that jammer, and the plant died before the constructor was done
pub fn taken(orders: &[Order], lab: i32, options: &[i32], own: f32, pace: impl Fn(&Order) -> f32) -> Option<Order> {
    orders
        .iter()
        .filter(|o| (o.lab == lab || (o.lab == 0 && options.contains(&o.def))) && o.worth > 0.0)
        .map(|o| (pace(o), o))
        .filter(|x| x.0 > own.max(0.0))
        .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.buyer.cmp(&a.1.buyer)))
        .map(|x| *x.1)
}

/// An ally's lab that passes our order over: past the time it said it could begin, it builds for its own team still. Its
/// constructors are no longer counted on, and a lab of our own is weighed without them. One busy with another ally's
/// constructor is no such lab: ours comes after. Nor is one still being built: it passes nobody over
pub fn passed_over(o: &Order, l: &AllyLab, frame: i32) -> bool {
    !o.begun && o.lab != 0 && o.lab == l.lab && l.making == -1 && (frame - o.frame) as f32 > o.wait * FPS + army::REDECIDE_FRAMES as f32
}

/// The lab that builds order `o` for its buyer now, if one does: the order stands until it comes. One asked for before its
/// lab stood is built by any lab of the holder's
pub fn at_work(o: &Order, labs: &[AllyLab]) -> Option<i32> {
    labs.iter()
        .find(|l| l.lab != 0 && l.making == o.buyer && (l.lab == o.lab || (o.lab == 0 && l.team == o.holder)))
        .map(|l| l.lab)
}

/// Whether order `o` is still waited for: its lab stands or is still being built, and once begun, still builds it
pub fn stands(o: &Order, labs: &[AllyLab]) -> bool {
    if o.begun {
        at_work(o, labs).is_some()
    } else {
        labs.iter().any(|l| l.lab == o.lab || (o.lab == 0 && l.team == o.holder))
    }
}

/// What is owed for order `o` at `price`, metal and energy, after order `was` with `owed` left: the same constructor of the
/// same team is paid for once, however often it is weighed again, and another is owed whole
pub fn price_left(was: Option<&Order>, owed: Option<(i32, [f32; 2])>, o: &Order, price: [f32; 2]) -> Option<(i32, [f32; 2])> {
    if was.is_some_and(|w| (w.holder, w.def) == (o.holder, o.def)) { owed } else { Some((o.holder, price)) }
}

/// What a constructor asked for anew costs us: what was left to pay of the same one of the same team when we took its
/// order back (`kept`: team, kind, left), as what was sent stayed with that team. v1a107 team 3 had paid 86 metal by 7:13,
/// took its order back and owed the whole 580 again at 9:09
pub fn due(kept: Option<(i32, i32, [f32; 2])>, holder: i32, def: i32, price: [f32; 2]) -> [f32; 2] {
    kept.filter(|k| (k.0, k.1) == (holder, def)).map_or(price, |k| k.2)
}

/// How many constructors are worth buying of an ally's lab: each one's gain (`stream`, the first the best) over its cost
/// `cost`, while `metal` and `energy` pay for it. Gives what they add, and the metal and energy they take
pub fn worth_buying(stream: &[f32], cost: f32, each: [f32; 2], metal: f32, energy: f32) -> (f32, f32, f32) {
    let mut out = (0.0, 0.0, 0.0);
    for &gain in stream {
        if gain <= cost || out.1 + each[0] > metal || out.2 + each[1] > energy {
            break;
        }
        out = (out.0 + gain, out.1 + each[0], out.2 + each[1]);
    }
    out
}

/// A builder of ours on its way to put up an extractor
#[derive(Clone, Copy, Debug)]
pub struct SpotTrip {
    pub ally: i32,
    pub team: i32,
    pub bid: i32,
    /// the frame it was sent, and the one its walk and build were forecast to be done by
    pub from: i32,
    pub until: i32,
    pub at: Vec3,
}

/// The walks of a side's builders to their jobs, on the ground or in the air: the seconds walked and the deaths in each band
/// of the way from their team's start to the enemy's, and the seconds the side had walked at each of its later deaths
struct Walks {
    ally: i32,
    air: bool,
    secs: [f64; BANDS],
    died: [f64; BANDS],
    /// all the seconds walked, all the deaths
    walked: f64,
    deaths: usize,
    /// `walked` at each death of the later half, and at the one before them
    marks: std::collections::VecDeque<f64>,
}

/// How many of `deaths` are the later half
fn later(deaths: usize) -> usize {
    deaths.div_ceil(2)
}

/// A builder's walk is over: `secs` of it walked, from `from` to `to` of the way out, killed at `died` before it came to
/// its job
fn walked(ally: i32, air: bool, secs: f32, (from, to): (f32, f32), died: Option<f32>) {
    WALKS.with(|w| {
        let mut w = w.borrow_mut();
        let i = w.iter().position(|x| (x.ally, x.air) == (ally, air)).unwrap_or_else(|| {
            let marks = std::collections::VecDeque::new();
            w.push(Walks { ally, air, secs: [0.0; BANDS], died: [0.0; BANDS], walked: 0.0, deaths: 0, marks });
            w.len() - 1
        });
        let x = &mut w[i];
        for out in along(from, to) {
            x.secs[band(out)] += secs as f64 / BANDS as f64;
        }
        x.walked += secs as f64;
        if let Some(out) = died {
            x.died[band(out)] += 1.0;
            x.deaths += 1;
            x.marks.push_back(x.walked);
            while x.marks.len() > later(x.deaths) + 1 {
                x.marks.pop_front();
            }
        }
    });
}

/// What the whole side's walks came to this game, on the ground and then in the air: the deaths a second over the later
/// half of the deaths, the seconds walked in each band and the deaths in each (`way_deaths`)
pub fn walks(ally: i32) -> Vec<f64> {
    WALKS.with(|w| {
        let w = w.borrow();
        let mut v = Vec::with_capacity(2 * WAY_ROW);
        for air in [false, true] {
            match w.iter().find(|x| (x.ally, x.air) == (ally, air)) {
                Some(x) => {
                    let n = later(x.deaths);
                    let since = if x.marks.len() > n { x.marks[0] } else { 0.0 };
                    v.push(if x.walked > since { n as f64 / (x.walked - since) } else { 0.0 });
                    v.extend(x.secs);
                    v.extend(x.died);
                }
                None => v.extend([0.0; WAY_ROW]),
            }
        }
        v
    })
}

/// A builder of the side walked `walk` seconds from one place to another of the way out, worked `work` seconds at a third,
/// and died at `fell` when it did. Each second is booked where it was spent, as the death is: booked where the job lay, a
/// builder shot on its way far out left its seconds at the job and its death on the way
fn lived(ally: i32, air: bool, walk: (f32, f32, f32), work: (f32, f32), fell: Option<f32>) {
    FATES.with(|f| {
        let mut f = f.borrow_mut();
        let i = f.iter().position(|x| x.0 == ally).unwrap_or_else(|| {
            f.push((ally, Fates::default()));
            f.len() - 1
        });
        for out in along(walk.1, walk.2) {
            f[i].1.worked(air, out, walk.0 / BANDS as f32);
        }
        f[i].1.worked(air, work.1, work.0);
        if let Some(out) = fell {
            f[i].1.fell(air, out);
        }
    });
}

/// A raid party of the side ended: worth weighed, worth taken, loss weighed, metal lost, added to what all its teams' raids did
pub fn raid_ended(ally: i32, did: [f32; 4]) {
    add_up(&SENT_RAIDS, ally, did);
}

/// One of the side fell to an aircraft, `worth` of it: what they took of one base says what they do to the next (`job_tower_air`)
pub fn air_fell(ally: i32, worth: f32) {
    add_up(&AIR_TOOK, ally, [worth, 0.0, 0.0, 0.0]);
}

/// What aircraft took of the whole side, as `air_fell` adds it up: nothing while none has fallen to one
pub fn air_took(ally: i32) -> Vec<f64> {
    summed(&AIR_TOOK, ally)
}

/// The same party on its own, for the next to be priced by those of its size (`army::party_does`): the last `HUNT_BOOK` are kept
pub fn raid_each(ally: i32, did: [f32; 6]) {
    EACH_RAID.with(|r| {
        let mut r = r.borrow_mut();
        r.push((ally, did));
        if r.iter().filter(|x| x.0 == ally).count() > super::army::HUNT_BOOK {
            let first = r.iter().position(|x| x.0 == ally).unwrap_or(0);
            r.remove(first);
        }
    });
}

/// The side's ended parties one by one, six numbers each (`raid_each`)
pub fn raids_each(ally: i32) -> Vec<f64> {
    EACH_RAID.with(|r| r.borrow().iter().filter(|x| x.0 == ally).flat_map(|x| x.1.map(f64::from)).collect())
}

/// A scout's outing of the side ended: worth told, metal it placed, seconds out, 1 when it died, added to all its teams'
pub fn scout_ended(ally: i32, did: [f32; 4]) {
    add_up(&SENT_SCOUTS, ally, did);
}

/// One outcome added to its side's sums
fn add_up(book: &'static crate::seat::Book<Vec<(i32, [f32; 4])>>, ally: i32, did: [f32; 4]) {
    book.with(|r| {
        let mut r = r.borrow_mut();
        let i = r.iter().position(|x| x.0 == ally).unwrap_or_else(|| {
            r.push((ally, [0.0; 4]));
            r.len() - 1
        });
        r[i].1.iter_mut().zip(did).for_each(|(sum, x)| *sum += x);
    });
}

/// What the whole side's raids were weighed at and did, as `raid_ended` adds them up: nothing while none has ended
pub fn raids_ended(ally: i32) -> Vec<f64> {
    summed(&SENT_RAIDS, ally)
}

/// What the whole side's scouts were told to find and found, as `scout_ended` adds them up: nothing while none has ended
pub fn scouts_ended(ally: i32) -> Vec<f64> {
    summed(&SENT_SCOUTS, ally)
}

/// One side's sums out of such a book
fn summed(book: &'static crate::seat::Book<Vec<(i32, [f32; 4])>>, ally: i32) -> Vec<f64> {
    book.with(|r| r.borrow().iter().find(|x| x.0 == ally).map(|x| x.1.iter().map(|&v| v as f64).collect()).unwrap_or_default())
}

/// How long the whole side's builders lived this game, as `Fates::read` takes it: nothing while none has worked
pub fn lives_told(ally: i32) -> Vec<f64> {
    FATES.with(|f| f.borrow().iter().find(|x| x.0 == ally).map(|x| x.1.told()).unwrap_or_default())
}

/// Team `team`'s sums of what raids took of its buildings, in the place of the last ones it told
pub fn raids_are(ally: i32, team: i32, sums: [f64; crate::brain::est::hold::SUMS]) {
    RAIDS.with(|r| {
        let mut r = r.borrow_mut();
        r.retain(|x| (x.0, x.1) != (ally, team));
        r.push((ally, team, sums));
    });
}

/// A fighter told as free: unit, kind, x, z, and the raider of the ally's hunt it is on already, -1 for none
const FREE_ROW: usize = 5;
/// A fighter called: unit, raider, the meeting's x and z, the frame the raider leaves it, -1 when it is run down, and the
/// frame it sets off (`raid_goes`), -1 for at once
const CALL_ROW: usize = 6;

/// A fighter and its order: kind, its x and z, and the x and z it is sent to (`Brain::bound_for`)
const AIM_ROW: usize = 5;

/// What a team tells of its scouting: which of the three below, x, z, the sight, and the frame it happened
const SCOUT_ROW: usize = 5;
/// a look made
const LOOKED: f64 = 0.0;
/// a scout on its way there
const UNDER_WAY: f64 = 1.0;

/// What allies tell of their scouting, sorted out (`scout_news`)
#[derive(Default, Debug, PartialEq)]
pub struct ScoutNews {
    /// the places their scouts are on their way to, with each one's sight
    pub under_way: Vec<(Vec3, f32)>,
    /// the looks not told at the last reading: place, sight, frame
    pub looks: Vec<(Vec3, f32, i32)>,
}

/// The allies' rows as `told` now, against those of the reading before. A look is taken in once, when it is first
/// told: a row stays told for as long as a plan holds, and taken in again each time it would undo the clearing of our looks
/// at a new base found (`Brain::scout`). A scout under way counts for as long as it is told: with its scout dead or its team
/// fallen the place is open again
pub fn scout_news(told: &[f64], before: &[f64]) -> ScoutNews {
    let old = before.as_chunks::<SCOUT_ROW>().0;
    let mut news = ScoutNews::default();
    for r in told.as_chunks::<SCOUT_ROW>().0 {
        let at = Vec3 { x: r[1] as f32, y: 0.0, z: r[2] as f32 };
        let sight = r[3] as f32;
        if r[0] == UNDER_WAY {
            news.under_way.push((at, sight));
        } else if !old.contains(r) {
            news.looks.push((at, sight, r[4] as i32));
        }
    }
    news
}

/// The scouting `team`'s allies tell of (`Anv_allyScouts`)
pub fn scouts_told(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    SCOUTS.with(|r| told_rows(r, ally, team, frame))
}

/// One team's rows in place of what it told before
fn tell_rows(list: &std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>>, ally: i32, team: i32, frame: i32, rows: Vec<f64>) {
    let mut r = list.borrow_mut();
    r.retain(|x| (x.0, x.1) != (ally, team));
    r.push((ally, team, frame, rows));
}

/// Whether a held plan is weighed again for an ally's lab of the tier above: it holds such a lab itself (`plans_one`), and
/// was priced (`was`) before any ally told of one (`now`). What the allies would order of ours is nothing once they order
/// there (`asked_of`). Followed on, v1a122's T0 and T1 set out for an advanced lab each "as planned" 17 and 50 s after T3
/// had told of its own (f=7215, 7711, 8701): three stood by 9:13, none of them shared
pub fn ally_lab_new(was: bool, now: bool, plans_one: bool) -> bool {
    plans_one && now && !was
}

/// The rows of `team`'s allies. What was told longer ago than a plan holds is left out: a team that fell calls nobody
fn told_rows(list: &std::cell::RefCell<Vec<(i32, i32, i32, Vec<f64>)>>, ally: i32, team: i32, frame: i32) -> Vec<f64> {
    let fresh = |at: i32| (0..=army::REDECIDE_FRAMES).contains(&(frame - at));
    list.borrow().iter().filter(|x| x.0 == ally && x.1 != team && fresh(x.2)).flat_map(|x| x.3.iter().copied()).collect()
}

/// The fighters `team`'s allies have free, and the units their hunts call (`Anv_allyFree`, `Anv_allyCalls`)
pub fn free_told(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    FREE.with(|r| told_rows(r, ally, team, frame))
}

/// See `free_told`
pub fn calls_told(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    CALLS.with(|r| told_rows(r, ally, team, frame))
}

/// A team's front as it last weighed it (`Army::front`: at stake, what comes, the towers' damage and health), and the units
/// that hold it (id, kind)
pub type Front = ((f32, f32, f32, f32), Vec<(i32, i32)>);

/// A front as numbers: how many hold it, the four of it, then each one's id and kind
fn front_row(f: &Front) -> Vec<f64> {
    let head = [f.1.len() as f64, f.0 .0 as f64, f.0 .1 as f64, f.0 .2 as f64, f.0 .3 as f64];
    head.into_iter().chain(f.1.iter().flat_map(|u| [u.0 as f64, u.1 as f64])).collect()
}

/// The fronts told one after another (`front_row`)
fn front_rows(mut told: &[f64]) -> Vec<Front> {
    let mut out = Vec::new();
    while let [n, stake, comes, dps, hp, rest @ ..] = told {
        let (held, next) = rest.split_at((2 * *n as usize).min(rest.len()));
        let units = held.as_chunks::<2>().0.iter().map(|u| (u[0] as i32, u[1] as i32)).collect();
        out.push(((*stake as f32, *comes as f32, *dps as f32, *hp as f32), units));
        told = next;
    }
    out
}

/// The fronts `team`'s allies hold (`Anv_allyFronts`)
pub fn fronts_told(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    FRONTS.with(|r| told_rows(r, ally, team, frame))
}

/// The fronts our allies hold: what a goal of ours that lends their fighters is charged for (`Brain::raid_party`)
pub fn fronts_of_allies(g: &Game) -> Vec<Front> {
    let _reader = crate::cause::Reader::new();
    let (ally, team, frame) = (g.ally, g.team, g.frame);
    front_rows(&crate::tape::shared(g.id, &format!("Anv_allyFronts {ally}"), || fronts_told(ally, team, frame)))
}

/// Where the fighters of `team`'s allies are ordered (`Anv_allyAims`)
pub fn aims_told(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    AIMS.with(|r| told_rows(r, ally, team, frame))
}

/// Our allies' fighters, where each stands and where it is ordered (kind, place, aim): who is coming to a base of ours is
/// read from it (`Brain::home_calls`)
pub fn aims_of_allies(g: &Game) -> Vec<(i32, Vec3, Vec3)> {
    let _reader = crate::cause::Reader::new();
    let (ally, team, frame) = (g.ally, g.team, g.frame);
    let told = crate::tape::shared(g.id, &format!("Anv_allyAims {ally}"), || aims_told(ally, team, frame));
    let at = |x: f64, z: f64| Vec3 { x: x as f32, y: 0.0, z: z as f32 };
    told.as_chunks::<AIM_ROW>().0.iter().map(|r| (r[0] as i32, at(r[1], r[2]), at(r[3], r[4]))).collect()
}

/// Our allies' part in a base's call (`Brain::home_calls`): their free fighters (unit, place, kind)
pub fn side_of_base(g: &Game) -> Vec<(i32, Vec3, i32)> {
    let _reader = crate::cause::Reader::new();
    let (ally, team, frame) = (g.ally, g.team, g.frame);
    let free = crate::tape::shared(g.id, &format!("Anv_allyFree {ally}"), || free_told(ally, team, frame));
    let calls = crate::tape::shared(g.id, &format!("Anv_allyCalls {ally}"), || calls_told(ally, team, frame));
    free_of_calls(&free, &calls)
}

/// `side_of_base` from what our allies told (rows of `FREE_ROW` and `CALL_ROW`). One that a goal or a base of theirs has called is
/// free for no other: told free, a second player would send a second force to the same group
fn free_of_calls(free: &[f64], calls: &[f64]) -> Vec<(i32, Vec3, i32)> {
    let called = goal_calls(calls);
    let free = free.as_chunks::<FREE_ROW>().0.iter().filter(|r| comes_free(r[4] as i32) && !called.contains(&(r[0] as i32)));
    free.map(|r| (r[0] as i32, Vec3 { x: r[2] as f32, y: 0.0, z: r[3] as f32 }, r[1] as i32)).collect()
}

#[cfg(test)]
mod side_of_base_tests {
    use super::*;

    /// v1a225: a base asks the whole side. An ally's free fighter can be called; one its goal or base has called is on its way
    /// there and called by nobody else; one on a hunt or at a post is its own team's
    #[test]
    fn a_base_calls_the_free_of_the_side_once() {
        let base = army::goal_mark(900) as f64;
        let free = [[1.0, 7.0, 10.0, 10.0, -1.0], [2.0, 7.0, 20.0, 20.0, -1.0], [3.0, 7.0, 30.0, 30.0, 55.0], [4.0, 7.0, 40.0, 40.0, -9.0]].concat();
        let ids = |calls: &[f64]| free_of_calls(&free, calls).iter().map(|m| m.0).collect::<Vec<_>>();
        assert_eq!(ids(&[2.0, base, 800.0, 800.0, 0.0, -1.0]), [1]);
        assert_eq!(ids(&[]), [1, 2]);
    }
}

/// What a fighter told to our allies is bound to, the last value of its row: nothing, a post of its own team, or (from 0)
/// the raider of a joint hunt. A hunt may call one at a post against its own group (`answers_to`); the line counts on none that is bound (`comes_free`)
const FREE_OF_ALL: i32 = -1;
/// See `FREE_OF_ALL`
const AT_A_POST: i32 = -2;

/// The last value of a fighter's row (`FREE_OF_ALL`): the raider of the joint hunt it is on, else the raider its post is
/// against, counted down from `AT_A_POST`
fn bound_to(raider: Option<i32>, post: Option<i32>) -> i32 {
    raider.unwrap_or(post.map_or(FREE_OF_ALL, |e| AT_A_POST - e))
}

/// Whether an ally's fighter so bound answers a group that holds the raiders `group` says: one free, on a hunt of it or
/// posted against it. One at another post is its own team's to weigh, who knows what that post saves
pub fn answers_to(on: i32, group: impl Fn(i32) -> bool) -> bool {
    on == FREE_OF_ALL || group(if on <= AT_A_POST { AT_A_POST - on } else { on })
}

/// Whether an ally's fighter so bound can be counted on to come to a stretch of the line: only one in its team's body is
/// sent there with it. Counted all together, those on hunts and at posts too, v1a147's line told on its allies for a middle
/// 3,542 from 5:00 to 10:00 where their bodies were 422, and in 65 of 101 choices less stood there than what came
pub fn comes_free(on: i32) -> bool {
    on == FREE_OF_ALL
}

/// The units the goals among these calls ask for (`army::goal_of`)
fn goal_calls(calls: &[f64]) -> std::collections::BTreeSet<i32> {
    calls.as_chunks::<CALL_ROW>().0.iter().filter(|r| army::goal_of(r[1] as i32).is_some()).map(|r| r[0] as i32).collect()
}

/// The units our allies' goals call at this moment, ours among them: read when a goal of our own is weighed (`raid_party`)
pub fn called_to_goals(g: &Game) -> std::collections::BTreeSet<i32> {
    let _reader = crate::cause::Reader::new();
    let (ally, team, frame) = (g.ally, g.team, g.frame);
    goal_calls(&crate::tape::shared(g.id, &format!("Anv_allyCalls {ally}"), || calls_told(ally, team, frame)))
}

/// Takes `units` for a goal of `team`: all of them, or none where another of our AIs took one within the last second, before
/// its calls were told to all (`tell_calls`). Looked up and taken in one hold of the book: our AIs think at once, each on its
/// own thread, and read who is free before any of them has told what it takes. In v1a219 21 pairs of goals went out in one
/// frame on the same units: at 29:44 T0 and T1 each sent "119", T0's had 118 of its allies' in it, none came, and one unit
/// went on alone and was booked as an attack of 119 that took nothing
pub fn claim(ally: i32, team: i32, frame: i32, units: &[i32]) -> bool {
    CLAIMS.with(|r| {
        let mut r = r.borrow_mut();
        r.retain(|c| (0..crate::brain::FPS as i32).contains(&(frame - c.2)));
        let free = !r.iter().any(|c| c.0 == ally && c.1 != team && units.contains(&c.3));
        if free {
            r.extend(units.iter().map(|&u| (ally, team, frame, u)));
        }
        free
    })
}

/// One of theirs, `e`, worth `worth`, shot `took` off a building of a player of `ally` (`Hitters::hit`)
pub fn building_hit(ally: i32, e: i32, worth: f32, took: f32, frame: i32, lives: impl Fn(i32) -> bool) {
    HITTERS.with(|h| {
        let mut h = h.borrow_mut();
        let i = h.iter().position(|x| x.0 == ally).unwrap_or_else(|| {
            h.push((ally, army::Hitters::default()));
            h.len() - 1
        });
        h[i].1.hit(e, worth, took, frame, lives);
    });
}

/// Who hit a building of `ally`'s: what a worth of them takes (`Hitters::takes`), then each one's id and the frame of its last hit
pub fn hitters_told(ally: i32) -> Vec<f64> {
    HITTERS.with(|h| {
        let h = h.borrow();
        let Some((_, x)) = h.iter().find(|x| x.0 == ally) else { return Vec::new() };
        std::iter::once(f64::from(x.takes())).chain(x.last.iter().flat_map(|(&e, &f)| [f64::from(e), f64::from(f)])).collect()
    })
}

/// `hitters_told` of our side, read: what a worth of them takes, and when each hit last
pub fn hitters_of(g: &Game) -> (f32, std::collections::BTreeMap<i32, i32>) {
    let _reader = crate::cause::Reader::new();
    let told = crate::tape::shared(g.id, &format!("Anv_allyHitters {}", g.ally), || hitters_told(g.ally));
    let rows = told.get(1..).unwrap_or(&[]).as_chunks::<2>().0;
    (told.first().map_or(0.0, |&r| r as f32), rows.iter().map(|r| (r[0] as i32, r[1] as i32)).collect())
}

#[cfg(test)]
mod hitters_tests {
    use super::{building_hit, hitters_told};

    /// v1a265 24:30: one who razes a player's base is known to all of its side, whoever leads the attack; the other side is told nothing
    #[test]
    fn who_hits_one_of_us_is_known_to_all() {
        building_hit(92, 31, 100.0, 50.0, 300, |_| true);
        building_hit(92, 32, 100.0, 0.0, 400, |_| true);
        assert_eq!(hitters_told(92), vec![0.25, 31.0, 300.0, 32.0, 400.0]);
        assert!(hitters_told(93).is_empty());
    }
}

/// How long one who tells nothing still counts (`grows`): it tells only when its economy has news, and the longest a living player had
/// none was 2,430 frames (practice game es_gr_1, T0 from 0:10; named anew at 1:42). Dropped after two rounds it lost the role meanwhile
const SILENT: i32 = 10 * army::REDECIDE_FRAMES;

/// What a player tells its side to have its part decided (`part`): the seconds the enemy needs to its base, how long it plans ahead for itself,
/// where its base is, the metal of its fighters and what it can still make of them before theirs are here (`can_make`)
#[derive(Clone, Copy, Debug, Default)]
pub struct Told {
    pub secs: f32,
    pub h: f32,
    pub home: [f32; 2],
    pub army: f32,
    pub can: f32,
    /// the seconds `can` is counted over
    pub warn: f32,
    /// the part a teammate asked of it in chat (`Brain::on_message`)
    pub asked: Option<bool>,
}

/// A part asked for, as the number it is told by (`part`'s key): 1 to grow, -1 to make units, 0 none
pub fn asked(n: f32) -> Option<bool> {
    (n != 0.0).then_some(n > 0.0)
}

/// A player's part in its side (`part`): who, when it last told and what, and whether it grows
#[derive(Clone, Copy, Debug)]
pub struct Part {
    ally: i32,
    team: i32,
    frame: i32,
    told: Told,
    grows: bool,
}

/// What those of a side who make units must add in the time theirs needs to us (`secs`) to hold for all we plan ahead (`h`): as much as theirs adds
/// in it (`pace`), and the same part of what we stand behind them (`theirs` over `ours`), less where we are ahead. Asked for this moment
/// alone, an army a little ahead on paper sent all four to grow: practice games es_qp_1, 3, 4, 5 at 8:00 stood at 2,300-6,600 metal of
/// fighters against 6,000-7,100 for the version before, with no more metal a second for it
pub fn side_needs(theirs: f32, ours: f32, pace: f32, secs: f32, h: f32) -> f32 {
    pace + (theirs - ours) * (secs / h.max(secs).max(1.0))
}

/// Who of a side makes units and who grows, all in one decision: `need` metal of fighters must be added to hold (`side_needs`), and those the
/// enemy reaches soonest make it until what they can add in time covers it; the rest grow. All make units where all of it isn't enough.
/// The safest grows as soon as the others keep up; each further one only where they also cover what theirs adds in as long again (`pace`): we
/// see about half of what they make (es_qp_3 at 6:17: 15 metal a second of fighters believed, 27 made), and two or three growing at once
/// brought no more metal. One that makes units goes back to growing only with as much again to spare, so that the next fighter of either
/// side changes nobody's part. A part a teammate asked for stands, and the others decide round it. `side`:
/// seconds to reach it, what it can make in time, whether it grows now, the part asked of it.
/// Owner, 2027-01-02: "why are those other 3 player set on a static guard role wihtout switching?" / "conditions change, those roles must
/// be adaptive". One named player alone grew or armed by the sign of the whole side's margin: v1a271 to 17:10 it changed eleven times and made
/// 14 metal a second at 10:00 (v1a270: 56), and while it armed nobody grew
pub fn who_grows(side: &[(f32, f32, bool, Option<bool>)], need: f32, pace: f32) -> Vec<bool> {
    let mut order: Vec<usize> = (0..side.len()).collect();
    order.sort_by(|&a, &b| side[a].0.total_cmp(&side[b].0).then(a.cmp(&b)));
    let safest = order.iter().copied().rfind(|&i| side[i].3.is_none());
    let asked = side.iter().filter(|p| p.3 == Some(false)).map(|p| p.1).sum::<f32>();
    let (mut grows, mut covered) = (vec![false; side.len()], asked);
    for i in order {
        if let Some(part) = side[i].3 {
            grows[i] = part;
            continue;
        }
        let still = pace * (f32::from(u8::from(Some(i) != safest)) + f32::from(u8::from(!side[i].2)));
        grows[i] = covered >= need + still;
        if !grows[i] {
            covered += side[i].1;
        }
    }
    grows
}

/// The part of `team` in its side (`who_grows`), decided for all of it by the first who asks in a round and read by the others, so there
/// is one decision and no two of them. `theirs` is their army as it stands, `pace` what they add to it until it can be here.
/// Told and decided in one hold of the book, as `claim`. One left alone has no side to grow for.
///
/// With it: whoever grows plans as far ahead as the longest of those who make units, the enemy has to get through them first; whoever makes
/// units gets the nearest base that grows, and how many make units round it. As numbers, for the tape: `[1, seconds]`, `[0, x, z, number]`, or
/// nothing while nobody grows
pub fn part(ally: i32, team: i32, frame: i32, me: Told, theirs: f32, pace: f32) -> Vec<f64> {
    PARTS.with(|r| {
        let (rows, rounds) = &mut *r.borrow_mut();
        let was = rows.iter().any(|p| (p.ally, p.team) == (ally, team) && p.grows);
        rows.retain(|p| (0..=SILENT).contains(&(frame - p.frame)) && (p.ally, p.team) != (ally, team));
        rows.push(Part { ally, team, frame, told: me, grows: was });
        rows.sort_by_key(|p| (p.ally, p.team));
        rounds.retain(|x| x.0 != ally || (0..army::REDECIDE_FRAMES).contains(&(frame - x.1)));
        if !rounds.iter().any(|x| x.0 == ally) {
            rounds.push((ally, frame));
            let side: Vec<&mut Part> = rows.iter_mut().filter(|p| p.ally == ally).collect();
            let now: Vec<_> = side.iter().map(|p| (p.told.secs, p.told.can, p.grows, p.told.asked)).collect();
            let ours = side.iter().map(|p| p.told.army).sum::<f32>();
            let need = side_needs(theirs, ours, pace, me.warn, me.h);
            let parts = if side.len() > 1 { who_grows(&now, need, pace) } else { vec![now[0].3 == Some(true)] };
            side.into_iter().zip(parts).for_each(|(p, g)| p.grows = g);
        }
        let side = || rows.iter().filter(|p| p.ally == ally);
        let arms = || side().filter(|p| !p.grows);
        if side().any(|p| p.team == team && p.grows) {
            return vec![1.0, f64::from(arms().map(|p| p.told.h).fold(0.0, f32::max))];
        }
        let d2 = |p: &&Part| (p.told.home[0] - me.home[0]).hypot(p.told.home[1] - me.home[1]);
        let near = side().filter(|p| p.grows).min_by(|a, b| d2(a).total_cmp(&d2(b)));
        near.map_or(Vec::new(), |p| vec![0.0, f64::from(p.told.home[0]), f64::from(p.told.home[1]), arms().count() as f64])
    })
}

/// Whether a unit of this `cost` may be made by who grows: a fighter only of metal it has no work for, what is thrown away in the forecast (`spill`)
/// or what it holds beyond what the buildings begun still take (`held`, `owed`); anything else as ever. By the forecast alone every metal
/// held had a job to come: v1a269's grower stood with two Advanced Fusion Reactors, 41,597 of 41,600 metal and 1,780 metal of army
/// against 80,000 (35:00; owner: "will you start printing units with the two afus?")
pub fn grower_makes(fighter: bool, cost: f32, spill: f32, held: f32, owed: f32) -> bool {
    !fighter || spill.max(held - owed) >= cost
}

/// Whether an idle lab can go back into metal as far as its units say: one that only waits for energy makes units again as soon as that is
/// there. v1a269 24:46: the Experimental Gantry, done 2.5 s before, could pay no unit's energy that moment, was told worth nothing and
/// reclaimed by its own builder, 7,900 metal, while 12,400 energy a second were ten minutes off
pub fn lab_useless(refused_for_energy: bool) -> bool {
    !refused_for_energy
}

/// What who grows loses by eating a lab of `cost` none of whose units is worth making: nothing where the store has `room` for all of
/// it, else it is not eaten yet. What the lab would make fed in full isn't lost: that is fighters, and those are its guards' to make
/// Nor while our side wouldn't hold without what the lab could make in time (`makes`), now or over all we plan for (`later`, `hold_later`): a lab is
/// for later too. v1a270 27:43: the grower's only Advanced Bot Lab went while our side held for that moment, the next stood at 37:20, and the army
/// between was 319 metal of its 95,000
pub fn grower_eats(cost: f32, room: f32, makes: f32, later: f32) -> f32 {
    if room >= cost && later >= makes { 0.0 } else { f32::INFINITY }
}

/// The part of an ally's building at `at` that one of the `n` guards of the base `grower` counts as its own to lose: an equal share of what stands
/// nearer that base than its own `home`, nothing of the rest, and nothing where nobody grows
pub fn guard_share(grower: Option<(Vec3, f32)>, home: Vec3, at: Vec3) -> f32 {
    grower.filter(|(base, _)| at.d2(base) < at.d2(&home)).map_or(0.0, |(_, n)| 1.0 / n.max(1.0))
}

/// How often a builder dies to foes nobody saw on its walk from `from` to `to` (seconds of walk past our own ground) over `secs`: as our side's builders
/// did this game. The same for the Commander as for any other, so it isn't asked which it is: excepted until 2027-01-01, it was sent to extractors
/// 5,000 and more out for nothing (v1a266), and two died on the way in the Fallendell 3v3
pub fn unseen(ways: &[WayDeaths; 2], b: &Def, from: f32, to: f32, secs: f32) -> f32 {
    ways[b.flies as usize].dies(from, to, secs)
}

#[cfg(test)]
mod grows_tests {
    use super::{guard_share, grower_eats, grower_makes, part, SILENT};

    /// es_gx_1 to 3: nobody made the army the grower left out. Its base is its guards', shared among them. The opposites: an ally's building nearer our
    /// own base is no more ours than before, and with nobody growing none is
    #[test]
    fn the_growers_base_is_its_guards_to_lose() {
        let at = |x: f32| crate::game::Vec3 { x, y: 0.0, z: 0.0 };
        let grower = Some((at(0.0), 3.0));
        let all: f32 = (0..3).map(|i| guard_share(grower, at(5000.0 + 1000.0 * i as f32), at(300.0))).sum();
        assert!((all - 1.0).abs() < 1e-6, "once among the three, not three times over");
        assert_eq!(guard_share(grower, at(5000.0), at(4500.0)), 0.0);
        assert_eq!(guard_share(None, at(5000.0), at(300.0)), 0.0);
    }

    /// v1a269 at 35:00: a full store is fighters, whatever is planned with it; what a reactor begun still takes is not
    #[test]
    fn a_growers_full_store_becomes_fighters() {
        assert!(super::grower_makes(true, 650.0, 0.0, 41_597.0, 9_700.0));
        assert!(!super::grower_makes(true, 650.0, 0.0, 5_000.0, 9_700.0));
    }

    /// v1a269 24:46: the Gantry refused for energy stays; the opposite: one whose units are all worth less than they cost may go
    #[test]
    fn a_lab_waiting_for_energy_is_not_eaten() {
        assert!(!super::lab_useless(true) && super::lab_useless(false));
    }

    /// es_gr_1: 30 Construction Bots worth nothing, one by one. The lab goes back into metal; with no room for it, it waits
    #[test]
    fn a_growers_useless_lab_is_eaten_when_there_is_room() {
        assert_eq!(grower_eats(500.0, 1600.0, 800.0, 900.0), 0.0);
        assert!(grower_eats(500.0, 499.0, 800.0, 900.0).is_infinite());
        assert!(grower_eats(500.0, 1600.0, 800.0, 700.0).is_infinite(), "we wouldn't hold without it");
    }

    /// Nearest to the enemy first make the units the side misses; the rest grow, several, one or none as it goes; and the opposite: no
    /// change for a little more or less
    #[test]
    fn as_many_grow_as_the_side_can_spare() {
        let side = |g: [bool; 4]| [(60.0, 900.0, g[0], None), (90.0, 700.0, g[1], None), (70.0, 800.0, g[2], None), (80.0, 600.0, g[3], None)];
        let none = [false; 4];
        assert_eq!(super::who_grows(&side(none), 5_000.0, 300.0), none, "all of it isn't enough");
        assert_eq!(super::who_grows(&side(none), 500.0, 300.0), [false, true, false, true], "the nearest two cover it twice over");
        assert_eq!(super::who_grows(&side(none), 1_500.0, 300.0), [false, true, false, false], "a third for what theirs adds meanwhile");
        let grow = [false, true, false, true];
        assert_eq!(super::who_grows(&side(grow), 1_300.0, 300.0), grow, "and who grows goes on");
        assert_eq!(super::who_grows(&side(grow), 1_380.0, 300.0), grow, "80 more of theirs change nobody");
        assert_eq!(super::who_grows(&side(grow), 1_800.0, 300.0), [false, true, false, false], "until they don't cover it");
        // asked in chat: the nearest grows though the side needs its units, and the others cover it; the farthest makes them unasked for
        let mut told = side(none);
        told[0].3 = Some(true);
        assert_eq!(super::who_grows(&told, 500.0, 300.0), [true, true, false, false]);
        told[1].3 = Some(false);
        assert_eq!(super::who_grows(&told, 300.0, 300.0), [true, false, false, true], "what one asked to makes counts first");
    }

    /// es_qp_3 at 6:17: 875 of theirs standing, 918 more a minute, 1,300 of ours: read for that moment nobody had to make units; keeping up with
    /// theirs takes three of the four (419, 346, 342 and 350 in time). And the opposite: one far behind theirs makes up for it over the plan, not at once
    #[test]
    fn holding_is_keeping_up() {
        let need = super::side_needs(875.0, 1_300.0, 918.0, 62.0, 600.0);
        let side = [(62.0, 419.0, true, None), (61.0, 350.0, true, None), (47.0, 346.0, true, None), (50.0, 342.0, true, None)];
        assert_eq!(super::who_grows(&side, need, 918.0), [true, false, false, false]);
        assert!((875.0 + 918.0 - 1_300.0) < 2.0 * 346.0, "read for the moment, two held");
        assert!(super::side_needs(9_000.0, 3_000.0, 918.0, 62.0, 600.0) < 2_000.0);
    }

    /// Fallendell 3v3, 2027-01-01: our three made the same army each and nobody grew. Decided once a round for all of them; one that falls
    /// silent is out, and what it covered is the others' to cover
    #[test]
    fn a_sides_parts_are_one_decision() {
        let me = |t: i32, can: f32| super::Told { secs: 60.0 + t as f32, h: 600.0 + t as f32, home: [t as f32; 2], army: 1_000.0, can, warn: 60.0, asked: None };
        let round = |f: i32, on: &[i32], theirs: f32| -> Vec<Vec<f64>> { on.iter().map(|&t| part(95, t, f, me(t, 500.0), theirs, 100.0)).collect() };
        round(0, &[1, 2, 3], 3_400.0);
        let got = round(300, &[1, 2, 3], 3_400.0);
        assert_eq!(got, [vec![0.0, 2.0, 2.0, 1.0], vec![1.0, 601.0], vec![1.0, 601.0]], "the nearest makes units, two grow");
        assert_eq!(part(95, 2, 310, me(2, 500.0), 90_000.0, 100.0), [1.0, 601.0], "no second decision in the round");
        assert!(round(600, &[1, 2, 3], 90_000.0).iter().all(|p| p.is_empty()), "theirs outgrows us: all make units");
        round(900, &[2, 3], 2_400.0);
        let left = round(600 + SILENT + 1, &[2, 3], 2_400.0);
        assert_eq!(left, [vec![0.0, 3.0, 3.0, 1.0], vec![1.0, 602.0]], "1 fell: the next one covers it");
    }

    /// The opposite: nobody grows without a guard, and the grower still makes builders, and fighters of what it would throw away
    #[test]
    fn alone_nobody_grows_and_spare_metal_arms() {
        let me = super::Told { secs: 60.0, h: 600.0, army: 900.0, can: 900.0, ..Default::default() };
        assert!(part(96, 1, 300, me, 0.0, 0.0).is_empty() && part(96, 1, 600, me, 0.0, 0.0).is_empty());
        assert!(!grower_makes(true, 130.0, 0.0, 900.0, 900.0) && grower_makes(true, 130.0, 400.0, 0.0, 0.0) && grower_makes(false, 130.0, 0.0, 0.0, 0.0));
    }
}

/// Whether `team` leads the one attack of its side: it does already, or nobody does. With `lead` false it lets go. Looked up and taken in
/// one hold of the book, as `claim`. One that said nothing for as long as a plan holds leads no longer: it fell
pub fn leads_attack(ally: i32, team: i32, frame: i32, lead: bool) -> bool {
    ATTACK.with(|r| {
        let mut r = r.borrow_mut();
        r.retain(|a| (0..=army::REDECIDE_FRAMES).contains(&(frame - a.2)) && (a.0, a.1) != (ally, team));
        let free = lead && !r.iter().any(|a| a.0 == ally);
        if free {
            r.push((ally, team, frame));
        }
        free
    })
}

#[cfg(test)]
mod attack_tests {
    use super::leads_attack;

    /// v1a264: five and more attacks out at once. One leads, until it lets go or falls silent; the other side's is its own
    #[test]
    fn a_side_has_one_attack_and_one_who_leads_it() {
        assert!(leads_attack(90, 1, 100, true) && !leads_attack(90, 2, 100, true));
        assert!(leads_attack(91, 5, 100, true), "the other side");
        assert!(leads_attack(90, 1, 130, true), "kept by who leads it");
        assert!(!leads_attack(90, 1, 160, false) && leads_attack(90, 2, 160, true), "let go, another leads");
        assert!(leads_attack(90, 3, 160 + crate::brain::army::REDECIDE_FRAMES + 1, true), "one that fell");
    }
}

/// Our allies' free fighters that no other ally's goal has called (unit, kind, place, what it is bound to: `FREE_OF_ALL`), and the raiders an ally
/// already leads a joint hunt on: read when a raider of ours is won by no set of our own (`Brain::hunt`)
pub fn free_of_allies(g: &Game) -> (Vec<(i32, i32, Vec3, i32)>, std::collections::BTreeSet<i32>) {
    let _reader = crate::cause::Reader::new();
    let (ally, team, frame) = (g.ally, g.team, g.frame);
    let free = crate::tape::shared(g.id, &format!("Anv_allyFree {ally}"), || free_told(ally, team, frame));
    let calls = crate::tape::shared(g.id, &format!("Anv_allyCalls {ally}"), || calls_told(ally, team, frame));
    let asked = goal_calls(&calls);
    let at = |x: f64, z: f64| Vec3 { x: x as f32, y: 0.0, z: z as f32 };
    (
        free.as_chunks::<FREE_ROW>().0.iter().filter(|r| !asked.contains(&(r[0] as i32))).map(|r| (r[0] as i32, r[1] as i32, at(r[2], r[3]), r[4] as i32)).collect(),
        calls.as_chunks::<CALL_ROW>().0.iter().map(|r| r[1] as i32).collect(),
    )
}

/// Team `team` tells its allies where its fighters stand (`OwnLists::clumps`), in place of what it told before
pub fn fighters_are(ally: i32, team: i32, frame: i32, clumps: &[(Vec3, i32, u32)]) {
    let flat = clumps.iter().flat_map(|c| [c.1 as f64, c.0.x as f64, c.0.z as f64, c.2 as f64]).collect();
    FIGHTERS.with(|r| {
        let mut r = r.borrow_mut();
        r.retain(|x| (x.0, x.1) != (ally, team));
        r.push((ally, team, frame, flat));
    });
}

/// Where the fighters of `team`'s allies stand, as they told it, each clump as kind, x, z, count. What was told longer ago
/// than a plan holds (`REDECIDE_FRAMES`) is left out: a team that fell tells nothing more
pub fn fighters(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    FIGHTERS.with(|r| {
        let r = r.borrow();
        r.iter()
            .filter(|x| x.0 == ally && x.1 != team && (0..=crate::brain::army::REDECIDE_FRAMES).contains(&(frame - x.2)))
            .flat_map(|x| x.3.iter().copied())
            .collect()
    })
}

/// The whole side's sums of what raids took of its buildings (`est::hold::Raids::stands`)
pub fn raids(ally: i32) -> Vec<f64> {
    RAIDS.with(|r| {
        let r = r.borrow();
        (0..crate::brain::est::hold::SUMS).map(|i| r.iter().filter(|x| x.0 == ally).map(|x| x.2[i]).sum()).collect()
    })
}

/// One kind of walk as `walks` tells it: the pace, the seconds and the deaths of each band
const WAY_ROW: usize = 1 + 2 * BANDS;

/// How deadly the way is for our side's builders this game (`read_walks`): by where it leads, at the pace of the later half
/// of the deaths. One rate for the whole map and game told the walks to jobs beyond .4 of the way 95 deaths where 239
/// came; over 13 real 4v4s (v1a115 to v1a127, 1,958 walks to 15:00) this one is nearer in every game, log likelihood -1,515
/// to -1,423, 268 deaths told for 424 that came (`told=` had 232)
#[derive(Clone, Copy, Default)]
pub struct WayDeaths {
    /// deaths a second lately, and the seconds walked per death over the whole game
    pace: f32,
    per: f32,
    secs: [f32; BANDS],
    died: [f32; BANDS],
}

impl WayDeaths {
    /// A record for a test: one death in `per` seconds walked, none at 0
    #[cfg(test)]
    pub fn once_in(per: f32) -> Self {
        Self { per, pace: if per > 0.0 { 1.0 / per } else { 0.0 }, ..Default::default() }
    }

    /// The deaths a second `out` of the way: the record there (`near`), begun with one death in the side's mean time to one,
    /// so ground nobody walked near reads as the side's mean and not as safe; all of it by how much deadlier the game is
    /// lately
    fn rate(&self, out: f32) -> f32 {
        let i = band(out);
        self.pace * self.per * (self.died[i] + 1.0) / (self.secs[i] + self.per).max(f32::EPSILON)
    }

    /// The chance that a builder dies on a walk of `secs` from `from` to `to` of the way out. None while nobody has died
    pub fn dies(&self, from: f32, to: f32, secs: f32) -> f32 {
        if self.pace <= 0.0 {
            return 0.0;
        }
        let rate = along(from, to).map(|out| self.rate(out)).sum::<f32>() / BANDS as f32;
        1.0 - (-rate * secs.max(0.0)).exp()
    }
}

/// What `walks` tells, on the ground and in the air. A tape of before the bands tells none
fn way_deaths(v: &[f64]) -> [WayDeaths; 2] {
    let of = |v: &[f64]| {
        let mut d = WayDeaths { pace: v[0] as f32, ..Default::default() };
        for i in 0..BANDS {
            d.secs[i] = near(&v[1..], i);
            d.died[i] = near(&v[1 + BANDS..], i);
        }
        let died = v[1 + BANDS..].iter().sum::<f64>() as f32;
        d.per = if died > 0.0 { v[1..1 + BANDS].iter().sum::<f64>() as f32 / died } else { 0.0 };
        d
    };
    if v.len() == 2 * WAY_ROW { [of(&v[..WAY_ROW]), of(&v[WAY_ROW..])] } else { Default::default() }
}

/// What `of` counts in band `i` and near it, each other band for the less the farther it is: who kills in one band walks
/// and shoots into the next. By its own record alone a band beside a deadly one read as safe until somebody died in it:
/// over v1a145 to v1a153, where less than half the side's pace was told, 40 deaths told and 90 came. With its neighbours'
/// the next deaths were likelier told in 15 of 15 games (log likelihood +37 over those nine, +26 over six of v1a132-142).
/// Tried and worse: halves of the way each begun with the whole's rate (-23, better in one game of nine)
fn near(of: &[f64], i: usize) -> f32 {
    of[..BANDS].iter().enumerate().map(|(j, x)| x / (1 + i.abs_diff(j)) as f64).sum::<f64>() as f32
}

/// The band of a place `out` of the way from our start (0) to theirs (1)
fn band(out: f32) -> usize {
    ((out.clamp(0.0, 1.0) * BANDS as f32) as usize).min(BANDS - 1)
}

/// The places a walk from `from` to `to` of the way passes, as many as there are bands
fn along(from: f32, to: f32) -> impl Iterator<Item = f32> {
    (0..BANDS).map(move |i| from + (to - from) * (i as f32 + 0.5) / BANDS as f32)
}

/// How many bands the way from our start to theirs is counted in (`Fates`, `WayDeaths`): how fine the record is, not what is decided
const BANDS: usize = 20;

/// What became of our side's builders by how far out they worked: the seconds they spent on jobs in each band of the way from our
/// start to theirs, and the deaths in it, on the ground ([0]) and in the air ([1]). One life for the whole map priced an
/// upgrade inside our base like a trip to the front: over v1a110 to v1a114 to 15:00 a builder died once in 350 s on jobs in
/// the nearest .30 of the way and once in 85 s beyond .45, and v1a114's T0 read its home upgrade (208,2216) at 1,414 at
/// 7:15 and at -292 at 11:21, its constructors' life down from 539 s to 176 s
#[derive(Default)]
pub struct Fates {
    secs: [[f32; BANDS]; 2],
    died: [[f32; BANDS]; 2],
}

impl Fates {
    /// A builder was `secs` on a job `out` of the way
    pub fn worked(&mut self, air: bool, out: f32, secs: f32) {
        self.secs[air as usize][band(out)] += secs.max(0.0);
    }

    /// A builder died `out` of the way: counted where it fell, not where it was going, so aircraft shot over our base make
    /// the jobs in it deadly too (owner's game 2026-12-19: Construction Aircraft made on under three of their Fighters)
    pub fn fell(&mut self, air: bool, out: f32) {
        self.died[air as usize][band(out)] += 1.0;
    }

    /// The record as one row of numbers, for the other teams: seconds and deaths of each band, ground and then air
    fn told(&self) -> Vec<f64> {
        self.secs.iter().chain(&self.died).flatten().map(|&x| x as f64).collect()
    }

    /// The record `told` by the side; a row of another length (none told yet) is an empty one
    pub fn read(told: &[f64]) -> Fates {
        let mut f = Fates::default();
        if told.len() == 4 * BANDS {
            for (x, &t) in f.secs.iter_mut().chain(&mut f.died).flatten().zip(told) {
                *x = t as f32;
            }
        }
        f
    }

    /// How long a builder lives on jobs `out` of the way, in seconds: the seconds over the deaths of the bands about it,
    /// danger never falling with the way out (`rising`). Without end while none has died there. Until 2026-12-27 it was all
    /// the time spent no farther out than that over the deaths there, so every safe second at home made the front look
    /// safer: over v1a189 to v1a196, minutes 5 to 10, it told 30 deaths of ground builders where 244 came; this tells 188
    pub fn life(&self, air: bool, out: f32) -> f32 {
        let i = air as usize;
        rising(&self.secs[i], &self.died[i], band(out))
    }
}

/// The life in band `at`, seconds over deaths, of the bands' rising danger: a band where fewer died a second than nearer
/// home, or where nobody has been, is one with the bands before it (pooled neighbours, the likeliest rates that never fall)
fn rising(secs: &[f32; BANDS], died: &[f32; BANDS], at: usize) -> f32 {
    // (seconds, deaths, the last band of the group)
    let mut groups: Vec<(f32, f32, usize)> = Vec::with_capacity(BANDS);
    for (i, (&s, &d)) in secs.iter().zip(died).enumerate() {
        let mut new = (s, d, i);
        while let Some(&(s0, d0, _)) = groups.last() {
            if s0 > 0.0 && new.0 > 0.0 && d0 * new.0 < new.1 * s0 {
                break;
            }
            new = (s0 + new.0, d0 + new.1, i);
            groups.pop();
        }
        groups.push(new);
    }
    match groups.iter().find(|x| at <= x.2) {
        Some(&(s, d, _)) if d > 0.0 => (s / d).max(f32::EPSILON),
        _ => f32::INFINITY,
    }
}

/// The homes a new lab is looked for about: our `own`, and our `allies`' too once our labs are `lost` (`lab_homes`)
fn homes(own: Vec3, allies: impl Iterator<Item = Vec3>, lost: bool) -> Vec<Vec3> {
    std::iter::once(own).chain(allies.filter(|_| lost)).collect()
}

/// Tells our allies that a builder is sent to an extractor. Its trip before that one is over
pub fn going(trip: SpotTrip) {
    TRIPS.with(|t| {
        let mut t = t.borrow_mut();
        t.retain(|x| (x.ally, x.team, x.bid) != (trip.ally, trip.team, trip.bid) && x.from <= trip.from);
        t.push(trip);
    });
}

/// The spots `team`'s allies are on their way to, x and z of each. A builder not done by its own forecast holds no spot
/// any longer: it died with its team, or is stuck. Its extractor's frame, once begun, is seen as any building of theirs
pub fn trips(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    TRIPS.with(|t| {
        t.borrow()
            .iter()
            .filter(|x| x.ally == ally && x.team != team && x.from <= frame && frame <= x.until)
            .flat_map(|x| [x.at.x as f64, x.at.z as f64])
            .collect()
    })
}

/// The needs and hunts of one game end with its last AI: the library outlives a game
pub fn forget() {
    NEEDS.with(|n| n.borrow_mut().clear());
    ATTACK.with(|a| a.borrow_mut().clear());
    PARTS.with(|a| *a.borrow_mut() = Default::default());
    HITTERS.with(|h| h.borrow_mut().clear());
    HUNTS.with(|h| h.borrow_mut().clear());
    TRIPS.with(|t| t.borrow_mut().clear());
    WALKS.with(|w| w.borrow_mut().clear());
    FATES.with(|f| f.borrow_mut().clear());
    TRADES.with(|t| t.borrow_mut().clear());
    RAIDS.with(|r| r.borrow_mut().clear());
    SENT_RAIDS.with(|r| r.borrow_mut().clear());
    AIR_TOOK.with(|r| r.borrow_mut().clear());
    EACH_RAID.with(|r| r.borrow_mut().clear());
    SENT_SCOUTS.with(|r| r.borrow_mut().clear());
    FIGHTERS.with(|r| r.borrow_mut().clear());
    FREE.with(|r| r.borrow_mut().clear());
    AIMS.with(|r| r.borrow_mut().clear());
    FRONTS.with(|r| r.borrow_mut().clear());
    CALLS.with(|r| r.borrow_mut().clear());
    ON.with(|r| r.borrow_mut().clear());
    SCOUTS.with(|r| r.borrow_mut().clear());
    LABS.with(|l| l.borrow_mut().clear());
    ORDERS.with(|o| o.borrow_mut().clear());
}

impl Need {
    /// What it still lacks of `r` at `frame`: the seconds of its forecast yet to come, less what was sent, within its
    /// room. A forecast runs out, so a team that died, or whose shortage has passed, asks for nothing
    fn lacks(&self, r: usize, frame: i32) -> f32 {
        let past = ((frame - self.frame).max(0) as f32 / FPS) as usize;
        let ahead: f32 = self.gap[r].iter().skip(past).sum();
        (ahead.min(self.room[r]) - self.sent[r]).max(0.0)
    }
}

/// Books what a fighter of `kind` destroyed of `theirs`, or lost to it, for all players of the side
pub fn traded(ally: i32, kind: i32, theirs: i32, took: f32, lost: f32) {
    TRADES.with(|t| {
        let mut t = t.borrow_mut();
        let r = t.entry((ally, kind, theirs)).or_default();
        *r = (r.0 + took, r.1 + lost);
    });
}

/// What the side's fighters of `kind` did with each of their kinds so far (theirs, destroyed, lost), and what all its fighters did
pub fn trades(ally: i32, kind: i32) -> (Vec<(i32, f32, f32)>, (f32, f32)) {
    TRADES.with(|t| {
        let t = t.borrow();
        let all = t.range((ally, i32::MIN, i32::MIN)..=(ally, i32::MAX, i32::MAX)).fold((0.0, 0.0), |s, x| (s.0 + x.1 .0, s.1 + x.1 .1));
        (t.range((ally, kind, i32::MIN)..=(ally, kind, i32::MAX)).map(|x| (x.0 .2, x.1 .0, x.1 .1)).collect(), all)
    })
}

/// Tells our allies which raiders we hunt now, at each hunt round and each economy round
pub fn hunting(g: &Game, raiders: std::collections::BTreeSet<i32>) {
    HUNTS.with(|h| {
        let mut h = h.borrow_mut();
        h.retain(|x| (x.0, x.1) != (g.ally, g.team) && x.2 <= g.frame);
        h.push((g.ally, g.team, g.frame, raiders.into_iter().collect()));
    });
}

/// Tells our allies our hunters of raiders met in a fight (`Hunter::row`), at each hunt round: they go in with theirs
pub fn hunters_on(g: &Game, rows: Vec<[f64; army::ON_ROW]>) {
    ON.with(|r| tell_rows(r, g.ally, g.team, g.frame, rows.into_iter().flatten().collect()));
}

/// See `hunters_on` (`Anv_allyOn`)
pub fn on_told(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    ON.with(|r| told_rows(r, ally, team, frame))
}

/// The raiders `team`'s allies hunt, as told within the last decision round: a team that died tells no more, and what it
/// hunted is anyone's again
pub fn hunted(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    HUNTS.with(|h| {
        h.borrow()
            .iter()
            .filter(|x| x.0 == ally && x.1 != team && (0..=army::REDECIDE_FRAMES).contains(&(frame - x.2)))
            .flat_map(|x| x.3.iter().map(|&e| e as f64))
            .collect()
    })
}

/// The raiders our allies hunt, read as part of the world read as their starts are (`engine.rs`)
pub fn hunted_by_allies(g: &Game) -> std::collections::BTreeSet<i32> {
    let _reader = crate::cause::Reader::new();
    let (ally, team, frame) = (g.ally, g.team, g.frame);
    let v = crate::tape::shared(g.id, &format!("Anv_allyHunts {ally}"), || hunted(ally, team, frame));
    v.into_iter().map(|e| e as i32).collect()
}

/// The needs of `team`'s allies as numbers, nine a team, the last its army and what it can add in time: its number, then price and lack of metal and of energy, the energy a second
/// its idle metal wants, its energy store, and the energy a second it sends `team`. A need from a later frame is an earlier game's
pub fn needs(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    NEEDS.with(|n| {
        n.borrow()
            .iter()
            // (one that told nothing for so long has died: nothing comes from it, it wants nothing and its army is gone. v1a270 20:00 to
            // 28:00: the grower's energy was promised to T2, dead since 14:46, and T2's last army still counted as holding for us)
            .filter(|x| x.ally == ally && x.team != team && (0..=SILENT).contains(&(frame - x.frame)))
            .flat_map(|x| {
                let gives = x.gives.iter().filter(|s| s.0 == team).map(|s| s.1).sum();
                [x.team as f32, x.price[0], x.lacks(0, frame), x.price[1], x.lacks(1, frame), x.wants_e, x.e_sto, gives, x.holds, x.m_inc].map(|v| v as f64)
            })
            .collect()
    })
}

/// What our jobs never use of a store: the lowest it stands in the whole forecast (`path`), every planned job paid, less
/// what a building we wait to begin will take (`saving`): the forecast doesn't hold that one, and a team saving for a
/// building keeps its metal. What is `thrown` away is spare in any case
pub fn spare(path: &[f32], now: f32, thrown: f32, saving: f32) -> f32 {
    let low = path.iter().copied().fold(now, f32::min) - saving;
    low.max(thrown).clamp(0.0, now.max(0.0))
}

/// Whether this game tests one leader for the whole side (`ANV_ONE_LEADER` set where the game is started): read once a run
fn one_leader() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ANV_ONE_LEADER").is_some())
}

/// The team of side `ally` that leads all of it: its first. Every team finds the same one without asking, and as the
/// Commanders stay at their own starts, it only says from which start the side is led
fn leader(team_ally: impl IntoIterator<Item = (i32, i32)>, ally: i32) -> Option<i32> {
    team_ally.into_iter().filter(|x| x.1 == ally).map(|x| x.0).min()
}

/// The metal of fighters a player can still make in the `secs` their army needs to us: what its store and income hold of metal and of energy
/// (`has`: metal, energy), and no more than the build `power` of its labs and turrets puts in, a fighter taking `per` build time and
/// energy for each metal. Without a lab or a turret a full store makes nothing: v1a269's grower held 41,597 metal and lost with it
pub fn can_make(has: [f32; 2], power: f32, secs: f32, per: [f32; 2]) -> f32 {
    let built = power * secs / per[0].max(f32::EPSILON);
    let paid = if per[1] > 0.0 { has[1] / per[1] } else { f32::INFINITY };
    has[0].min(built).min(paid).max(0.0)
}

/// What a store (`cur`, `inc` a second) pays for in `secs` when units come first: all of it but what stands must draw (`upkeep`), as every
/// building job can wait. Taken as what our jobs leave over, it was nothing at every look: the grower read `can=0` with 600 build power
/// beside it, armed at 1:54 and changed its mind every ten seconds from 13:20 (practice game el_ql_1)
fn in_time(cur: f32, inc: f32, upkeep: f32, secs: f32) -> f32 {
    (cur + (inc - upkeep) * secs).max(0.0)
}

/// By how much our side holds their army (`theirs`): every player's fighters and what each can add before they are here. At 0 or more who
/// grows puts all into its economy, which makes more units later; under 0 it makes units until the gap is closed. Owner, 2027-01-02:
/// "the economy is never big enough... but you need to decide well when to go full eco and when to make units". v1a269: the three
/// guards had 3,137 against 1,599 at 4:00, 8,206 against 17,783 at 12:00, and the grower made none at either
pub fn hold_margin(ours: impl IntoIterator<Item = f32>, theirs: f32) -> f32 {
    ours.into_iter().sum::<f32>() - theirs
}

/// The energy a second a player wants from its allies, or under 0 what it can send them, never both: what its idle metal (`idle_m`, no job of its forecast takes it in `span` seconds)
/// costs to spend at `e_per_m`, the energy for each metal of what it has built so far, less what it has over itself (`over`); what it is
/// sent already (`given`) is in its forecast and so still wanted. The forecast's own shortage never said it: a job refused for energy is
/// in no forecast. v1a269 at 35:00: T1 with 33,011 of 33,100 metal told a lack of 57 energy, while T0 had 41,599 to spare.
/// Asked and sent by two sums, the poorest paid the richest: T2 with 20 energy a second of its own sent T0 50 to 142 while T0 sent it 12 to
/// 64 (practice game el_qk_4, 24:00 to 25:00)
pub fn energy_wanted(idle_m: f32, e_per_m: f32, span: f32, given: f32, over: f32) -> f32 {
    idle_m * e_per_m / span.max(1.0) + given - over
}

/// Who gets how much a second of the energy we have over (`over`): each what it wants, and where that is more than there is, all the
/// same part of it
pub fn streams(over: f32, wants: &[(i32, f32)]) -> Vec<(i32, f32)> {
    let all: f32 = wants.iter().map(|w| w.1).sum();
    if all <= 0.0 || over <= 0.0 {
        return Vec::new();
    }
    let part = (over / all).min(1.0);
    wants.iter().filter(|w| w.1 > 0.0).map(|w| (w.0, w.1 * part)).collect()
}

/// Who gets how much of what we can spare: the ally to whom one more is worth the most, if that is more than it is worth
/// to us. Two teams equally short, or equally full, send nothing
pub fn gift(spare: f32, ours: f32, allies: &[(i32, f32, f32)]) -> Option<(i32, f32)> {
    let (team, _, lack) = allies
        .iter()
        .filter(|a| a.1 > ours && a.2 > 0.0)
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))?;
    let x = spare.min(*lack).floor();
    (x > 0.0).then_some((*team, x))
}

/// Whether a wish for the constructors of a lab of the tier above is still told, from our allies' labs of that tier
/// (`AllyLab::lab`, 0 while it is only coming): till one stands. Its holder weighs the lab again all the way there, on
/// these wishes: silenced as soon as it was ordered, they took their own part out of its price, and the lab was dropped
/// for it (v1a115, Angel Crossing, T1's Advanced Vehicle Plant, ordered at 4,820 at 7:40 and -2,282 at 7:44; all three
/// allies' wishes at 0 by 7:55, and the side had no advanced lab all game).
/// Only a team with a finished lab (`lab_done`) wishes: to one without, every lab is of a tier above, and its own first one comes
/// before any order. v1a252 0:00 (4v4, Pinewood): T0 told of a Graverobber worth 13,758 it would order, began its own Bot Lab at
/// 0:46, and the other three each counted the whole of it for an Aircraft Plant, which can't make one (`made=15511 asked=13601`,
/// 1,909 without): two were begun as first plants at 2:05 and 2:07, a ground plant had to follow each, and the side had 10 plants
/// of 5,658 metal at 8:00 against 4 of 1,940
fn still_wished(lab_done: bool, above: impl IntoIterator<Item = i32>) -> bool {
    lab_done && above.into_iter().all(|lab| lab == 0)
}

impl Brain {
    /// Tells our allies our labs: the finished ones with the seconds until each can begin one more unit, and those that
    /// are a builder's job, on the way or at the frame. Logged as that list changes (`[ANV-TEAM] coming`)
    fn tell_labs(&mut self, g: &Game, eco: &econ::Eco) {
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        let room = [(eco.m_sto - eco.m_cur).max(0.0), (eco.e_sto - eco.e_cur).max(0.0)];
        let one = |lab, def, at, wait, making| AllyLab { ally, team, frame, lab, def, at, wait, making, room };
        let mut told: Vec<AllyLab> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).filter(|d| d.factory && !d.mobile && d.build_speed > 0.0).map(|d| (o, d)))
            .map(|(o, d)| {
                let next = self.fac_next.get(&o.id).and_then(|n| self.def(n.1)).map_or(0.0, |n| n.build_time / d.build_speed);
                let wait = self.lab_rem(o.id, d.build_speed).unwrap_or(0.0) + next;
                one(o.id, o.def, o.pos, wait, self.for_ally.get(&o.id).and_then(|x| x.first()).map_or(-1, |x| x.0))
            })
            .collect();
        let coming = self.labs_coming(-1);
        let kinds: Vec<i32> = coming.iter().map(|c| c.0).collect();
        if kinds != self.told_coming {
            let list: Vec<String> = coming
                .iter()
                .map(|c| format!("{}@{:.0},{:.0}:{:.0}s", self.def(c.0).map_or("?", |d| d.name.as_str()), c.1.x, c.1.z, c.2))
                .collect();
            g.log(&format!("[ANV-TEAM] f={frame} coming [{}]", list.join(" ")));
            self.told_coming = kinds;
        }
        told.extend(coming.into_iter().map(|(def, at, wait)| one(0, def, at, wait, -1)));
        labs_are(ally, team, frame, told);
    }

    /// Our allies' labs and what they ask of ours, read once a decision round. A lab that no longer stands is left out:
    /// a team that died tells no more, and its last word would stay
    fn read_labs(&mut self, g: &Game) {
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        let (l, o, w) = {
            let _reader = crate::cause::Reader::new();
            (
                crate::tape::shared(g.id, &format!("Anv_allyLabs {ally}"), || labs(ally, team, frame)),
                crate::tape::shared(g.id, &format!("Anv_allyOrders {ally}"), || orders(ally, team, frame)),
                crate::tape::shared(g.id, &format!("Anv_allyWishes {ally}"), || wishes(ally, team, frame)),
            )
        };
        self.ally_wishes = w.as_chunks::<2>().0.iter().map(|c| (c[0] as f32, c[1] as f32)).collect();
        self.ally_labs = l
            .as_chunks::<10>()
            .0
            .iter()
            .map(|c| AllyLab {
                ally,
                team: c[0] as i32,
                frame,
                lab: c[1] as i32,
                def: c[2] as i32,
                at: Vec3 { x: c[3] as f32, y: c[4] as f32, z: c[5] as f32 },
                wait: c[6] as f32,
                making: c[7] as i32,
                room: [c[8] as f32, c[9] as f32],
            })
            .filter_map(|mut x| {
                if x.lab != 0 {
                    return self.world.ally_bld.contains_key(&x.lab).then_some(x);
                }
                let foot = self.def(x.def).map_or(0.0, |d| d.xsize.max(d.zsize) as f32 * 8.0);
                let up = self.world.ally_frames.iter().find(|(id, _)| {
                    self.world.ally_bld.get(id).is_some_and(|b| b.0 == x.def && b.1.d2(&x.at) <= foot)
                });
                x.wait = coming_in(x.wait, up.map(|u| u.1))?;
                Some(x)
            })
            .collect();
        self.ally_orders = o
            .as_chunks::<8>()
            .0
            .iter()
            .map(|c| Order {
                ally,
                buyer: c[0] as i32,
                holder: team,
                lab: c[1] as i32,
                def: c[2] as i32,
                worth: c[3] as f32,
                frame,
                wait: 0.0,
                begun: false,
                left: [c[4] as f32, c[5] as f32],
                pays: [c[6] as f32, c[7] as f32],
            })
            .collect();
    }

    /// Whether an ally has a lab of the tier above `d` is of, or is building one: its constructors are ordered there
    pub(crate) fn ally_above(&self) -> bool {
        self.labs_above().next().is_some()
    }

    /// `ally_above` for a team with a finished lab. To one without, every lab is of a tier above (`tier_above`): an ally's
    /// first Vehicle Plant threw T0's and T1's opening plans away at 0:38 and 0:40, and T0's first lab went behind a Solar
    /// Collector (v1a122 replayed)
    pub(crate) fn ally_outdoes(&self) -> bool {
        self.lab_done() && self.ally_above()
    }

    /// Whether a lab of ours is finished
    fn lab_done(&self) -> bool {
        self.world.own.values().any(|o| o.done && self.def(o.def).is_some_and(|d| d.factory && !d.mobile))
    }

    /// Our allies' labs of the tier above ours, those only coming too (`AllyLab::lab` 0)
    fn labs_above(&self) -> impl Iterator<Item = &AllyLab> {
        self.ally_labs.iter().filter(|l| self.def(l.def).is_some_and(|d| self.tier_above(d)))
    }

    /// Tells our allies what the constructors of a lab of the tier above would gain us, so whoever weighs such a lab counts
    /// them (`asked_of`). The lab is any our builders can put up, its constructors walking from the nearest ally's base;
    /// the metal is what comes in over the horizon. Nothing is wished for with such a lab of ours or an ally's standing; one
    /// only coming is still wished for (`still_wished`)
    fn tell_wish(&self, g: &Game, eco: &econ::Eco) {
        let h = self.horizon(g);
        // (one of ours standing already: no lab is a tier above it, `tier_above`)
        let labs: std::collections::BTreeSet<i32> = if !still_wished(self.lab_done(), self.labs_above().map(|l| l.lab)) {
            Default::default()
        } else {
            let of = |o: &crate::world::Own| self.def(o.def).filter(|d| o.done && d.builder && d.mobile);
            self.world.own.values().filter_map(of).flat_map(|d| d.options.iter().copied()).collect()
        };
        // at metal's face value, as an order's worth is
        let face = econ::Eco { p_m: eco.p_m.min(1.0), ..eco.clone() };
        let far = self.world.ally_home.iter().filter(|x| *x.0 != g.team).map(|x| x.1.d2(&self.home)).fold(f32::INFINITY, f32::min);
        let best = labs
            .into_iter()
            .filter_map(|l| self.def(l).filter(|d| d.factory && !d.mobile && self.tier_above(d)))
            .flat_map(|l| l.options.iter().map(move |&o| (l, o)))
            .filter_map(|(l, o)| self.def(o).filter(|c| c.mobile && c.builder && !c.is_armed() && c.speed > 0.0).map(|c| (l, c)))
            .filter(|_| far.is_finite())
            .map(|(l, c)| {
                // along: from an ally's base to ours, for a lab not yet placed
                let stream = self.constructor_stream(g, &face, l, self.home, c, far / c.speed);
                let cost = c.value(self.defs.e_per_m);
                let (v, m, _) = worth_buying(&stream, cost, [c.cost_m, c.cost_e], eco.m_inc * h, eco.e_inc * h);
                // what its jobs were and what each further one of them gains, told with the wish: T2's in v1a114 went
                // 166, 12,900, 446 within 26 s and nothing said why
                let why = self.cv_note.borrow().get(&(c.id, face.p_m == 1.0)).cloned().unwrap_or_default();
                let gains: Vec<i32> = stream.iter().take(4).map(|x| *x as i32).collect();
                let first = stream.first().copied().unwrap_or(0.0);
                (v - cost * m / c.cost_m.max(f32::EPSILON), m, c.id, format!("gains={gains:?} pM={:.2} con={why}", face.p_m), first)
            })
            // - the most worth, and of wishes worth nothing the one whose first job gains the most
            .max_by(|a, b| a.0.total_cmp(&b.0).then(a.4.total_cmp(&b.4)))
            .map_or((0.0, 0.0, -1, String::new()), |x| (x.0.max(0.0), x.1, x.2, x.3));
        wish(Wish { ally: g.ally, team: g.team, frame: g.frame, worth: best.0, metal: best.1 });
        // told at nothing too, unless no lab of the tier above can be wished for: logged only above nothing, v1a114's T3 read as
        // wishing 8,628 from 4:00 to 7:00 when it may have wished nothing
        if best.2 >= 0 {
            g.log(&format!(
                "[ANV-TEAM] f={} wish {} worth={:.0} metal={:.0} allies={:?} {}",
                g.frame, self.def(best.2).map_or("?", |d| d.name.as_str()), best.0, best.1, self.ally_wishes, best.3
            ));
        }
    }

    /// What a lab `d` of ours gains our allies, whose constructors it makes in the lab time worth `room` metal that our own
    /// metal leaves idle, and in the time of our own output `ours` where that is worth less (`wished`); they pay for them. Weighed for us alone, a team's Advanced Vehicle Plant stood 2,000-14,000
    /// below nothing from 1:43 to 11:42 in v1a109 (4v4, Angel Crossing), each of the four teams finding the same, and the
    /// side's extractors went 26 against 34 at 10:00 to 20 against 55 with one upgraded all game. With one there or
    /// coming, an ally orders there and a second is worth nothing to them
    /// Their wishes are told as of now; of a lab that stands later each has `share` of the horizon left (`wish_later`)
    pub fn asked_of(&self, d: &Def, room: f32, ours: (f32, f32), share: f32) -> f32 {
        if !self.tier_above(d) || self.ally_above() {
            return 0.0;
        }
        let later: Vec<(f32, f32)> = self.ally_wishes.iter().map(|&w| wish_later(w, share)).collect();
        wished(&later, room, ours)
    }

    /// Asks an ally's lab of a tier above ours for the constructor that gains us the most over its cost. In v1a96 (4v4,
    /// Salt Reef) our four teams built five advanced labs and one of them ever upgraded an extractor: a lab costs what
    /// several advanced constructors do, and one lab makes them for the whole side. One is asked for at a time: the next
    /// is weighed with the last one at work. One is asked for as soon as an ally tells of a lab it is building, so the lab
    /// has the order when it stands (`taken`), and its price is owed from the order on (`pay`)
    fn buy(&mut self, g: &Game, eco: &econ::Eco) {
        // whether the lab is at it is seen first. Seen after the weighing, a constructor half built was taken back, or
        // another asked for: no price was ever paid, and three of the eight came to a team that had ordered something
        // else by then (sim lab1_ac, f=21873, 22405 and 34533)
        if let Some((o, lab)) = self.bought.filter(|o| !o.begun).and_then(|o| at_work(&o, &self.ally_labs).map(|l| (o, l))) {
            self.bought = Some(Order { begun: true, lab, ..o });
        }
        if let Some(o) = self.bought {
            let stands = stands(&o, &self.ally_labs);
            // one begun is waited for; one not begun yet is weighed again below, against every lab as it is now
            if stands && o.begun {
                return;
            }
            if !stands {
                // the lab is gone, or what it built for us died in it, and what was still owed for it with it
                order_over(g.ally, g.team);
                self.bought = None;
                self.owed = None;
                g.log(&format!("[ANV-TEAM] f={} lost order={} lab=#{}", g.frame, o.def, o.lab));
            }
        }
        // the last one came and is not paid off: no next one before
        if self.owed.is_some() && self.bought.is_none() {
            return;
        }
        // one paid for in part is not left for another lab's: what was sent stays with the ally it went to. A lab that
        // passes it over is left all the same
        let paid = self.bought.filter(|o| {
            let whole = self.def(o.def).map(|d| (o.holder, [d.cost_m, d.cost_e]));
            self.owed != whole && !self.ally_labs.iter().any(|l| passed_over(o, l, g.frame))
        });
        let face = econ::Eco { p_m: 1.0, ..eco.clone() };
        let mut best: Option<(f32, f32, AllyLab, i32)> = None;
        for l in self.ally_labs.iter().filter(|l| paid.is_none_or(|o| o.holder == l.team)) {
            let Some(ld) = self.def(l.def).filter(|d| self.tier_above(d)) else { continue };
            for c in ld.options.iter().filter_map(|&o| self.def(o)).filter(|c| c.mobile && c.builder && !c.is_armed()) {
                if paid.is_some_and(|o| o.def != c.id) {
                    continue;
                }
                let first = |e: &econ::Eco| self.constructor_stream(g, e, ld, l.at, c, l.wait).first().copied().unwrap_or(0.0);
                let net = first(eco) - eco.cost(c);
                if net > best.as_ref().map_or(0.0, |b| b.0) {
                    let cost = c.value(self.defs.e_per_m).max(f32::EPSILON);
                    best = Some((net, (first(&face) - cost) / cost, *l, c.id));
                }
            }
        }
        let Some((net, worth, l, def)) = best.filter(|b| b.1 > 0.0) else {
            // nothing there is worth its cost any more: an order not begun is taken back
            if let Some(o) = self.bought.take() {
                order_over(g.ally, g.team);
                // what was sent for it counts when it is asked for again (`due`)
                self.part_paid = Some((o.holder, o.def, self.owed.take().map_or([0.0; 2], |x| x.1)));
            }
            return;
        };
        let was = self.bought.filter(|o| (o.lab, o.def) == (l.lab, def));
        let (frame, wait) = was.map_or((g.frame, l.wait), |o| (o.frame, o.wait));
        let o = Order { ally: g.ally, buyer: g.team, holder: l.team, lab: l.lab, def, worth, frame: g.frame, wait, begun: false, left: [0.0; 2], pays: [0.0; 2] };
        ask_for(o);
        let price = due(self.part_paid, l.team, def, self.def(def).map_or([0.0; 2], |d| [d.cost_m, d.cost_e]));
        self.owed = price_left(self.bought.as_ref(), self.owed, &o, price);
        self.part_paid = self.part_paid.filter(|k| (k.0, k.1) != (l.team, def));
        self.bought = Some(Order { frame, ..o });
        self.tell_debt(g);
        if was.is_some() {
            return;
        }
        // a new debt is ranked with our own work at once (`priorities`)
        self.prio_due = crate::cause::now();
        g.log(&format!(
            "[ANV-TEAM] f={} buy {} from={} lab=#{} net={net:.0} worth={worth:.2} wait={:.0}",
            g.frame, self.def(def).map_or("?", |d| d.name.as_str()), l.team, l.lab, l.wait
        ));
    }

    /// Pays an ally for the constructor its lab builds for us: from the order on, all we have of what is owed, as far as the
    /// ally's stores have room. Owner, 2026-12-25: "they can send metal to each other" / "that's the usual practice". Paid
    /// only once begun, the price came in 14-244 metal at a time (v1a105) while the lab's own team stood on an empty store.
    /// A lab that passes the order over gets no more. Whether anything was sent
    fn pay(&mut self, g: &Game, have: [f32; 2]) -> bool {
        if self.bought.is_some_and(|o| self.ally_labs.iter().any(|l| passed_over(&o, l, g.frame))) {
            return false;
        }
        let Some((to, mut left)) = self.owed else { return false };
        let Some(at) = self.ally_labs.iter().position(|l| l.team == to) else { return false };
        let mut sent = false;
        for (r, res) in [g.res_m, g.res_e].into_iter().enumerate() {
            let x = left[r].min(have[r]).min(self.ally_labs[at].room[r]).max(0.0);
            if x >= 1.0 && g.send_resource(res, x, to) {
                left[r] -= x;
                // (its stores fill with it until they are read again)
                self.ally_labs[at].room[r] -= x;
                sent = true;
                g.log(&format!("[ANV-TEAM] f={} pay {}={x:.0} to={to} left={:.0}", g.frame, ["m", "e"][r], left[r]));
            }
        }
        self.owed = left.iter().any(|&x| x >= 1.0).then_some((to, left));
        self.tell_debt(g);
        if self.owed.is_none() && self.paying.take().is_some() {
            // paid off: what it held back goes to our own work again
            self.prio_due = crate::cause::now();
        }
        sent
    }

    /// Tells the lab we order of what is left to pay and what we pay a second: what `priorities` lets through (`paying`),
    /// no more than comes in. A debt ranked behind our own work pays nothing, and is told so
    pub(crate) fn tell_debt(&self, g: &Game) {
        let left = self.owed.map_or([0.0; 2], |o| o.1);
        let draw = self.paying.unwrap_or([0.0; 2]);
        debt_is(g.ally, g.team, left, [draw[0].min(g.income(g.res_m)), draw[1].min(g.income(g.res_e))]);
    }

    /// What we owe an ally's lab, as a job among our own: its worth per metal over the share still to pay and what it draws
    /// a second to be paid when the lab is done (`debt`), the lab's team, and what is left to pay where the lab is still being
    /// built (`paid_sooner`). None without an order
    pub(crate) fn debt_now(&self, frame: i32) -> Option<(f32, [f32; 2], i32, Option<[f32; 2]>)> {
        let (o, (_, left)) = (self.bought?, self.owed?);
        let d = self.def(o.def)?;
        let (key, draw) = debt(&o, left, [d.cost_m, d.cost_e], frame);
        Some((key, draw, o.holder, (o.lab == 0).then_some(left)))
    }

    /// Sends the ally's lab this second's part of what we owe it, while the debt is among the work that runs first
    /// (`priorities`). Only paid from the store once in ten seconds, it found what our own builders had left there: 414, 29
    /// and 430 metal were all three teams of v1a112 ever paid, and no advanced constructor came
    pub(crate) fn pay_on(&mut self, g: &Game) {
        let Some(draw) = self.paying else { return };
        let secs = self.paid_at.map_or(1.0, |f| (g.frame - f) as f32 / FPS);
        if secs < 1.0 {
            return;
        }
        self.paid_at = Some(g.frame);
        // (a pause since the last part is no debt of its own: at most one round's worth)
        let secs = secs.min(army::REDECIDE_FRAMES as f32 / FPS);
        let have = [g.current(g.res_m).min(draw[0] * secs), g.current(g.res_e).min(draw[1] * secs)];
        self.pay(g, have);
    }

    /// Sends the allies their streams (`streams`): half its store a time, so none runs dry between two, once a second at the most. Only
    /// down to what our own jobs take of our store. Sent once a round instead, ten seconds, a store of 2,450 took 245 a second at best
    pub(crate) fn stream_on(&mut self, g: &Game) {
        let Some(every) = self.giving.iter().map(|s| s.2 / (2.0 * s.1).max(1.0)).reduce(f32::min) else { return };
        let round = army::REDECIDE_FRAMES as f32 / FPS;
        let secs = self.streamed_at.map_or(1.0, |f| (g.frame - f) as f32 / FPS).min(round);
        if secs < every.clamp(1.0, round) {
            return;
        }
        self.streamed_at = Some(g.frame);
        let mut have = (g.current(g.res_e) - self.give_floor).max(0.0);
        for &(to, rate, _) in &self.giving {
            let x = (rate * secs).min(have).floor();
            if x >= 1.0 && g.send_resource(g.res_e, x, to) {
                have -= x;
            }
        }
    }

    /// In a test game with one leader (`one_leader`), whether we are one of the others: each second we give the leader every
    /// unit we have and offer it our whole store, and decide nothing. The leader starts with a full store of its own, so
    /// ours goes over as it spends: the game cuts what is offered to the room there is (`game_prevent_excessive_share.lua`).
    /// Without units we leave the leader's lists of allies' homes, labs and needs, and all the ground is its own to plan.
    /// The owner, 2026-12-26: "have one dominant player, and everyone else just fill the resources"; "just test it"
    pub(crate) fn hands_over(&mut self, g: &mut Game) -> bool {
        if !one_leader() {
            return false;
        }
        let Some(to) = leader(self.setup.team_ally.iter().map(|(&t, &a)| (t, a)), g.ally).filter(|&t| t != g.team) else {
            return false;
        };
        if g.frame % FPS as i32 != 0 {
            return true;
        }
        let (units, have) = {
            let _reader = crate::cause::Reader::new();
            (g.team_units(), [g.current(g.res_m), g.current(g.res_e)])
        };
        for u in units {
            let took = g.send_unit(u, to);
            g.log(&format!("[ANV-TEAM] f={} leader={to} gave #{u} took={took}", g.frame));
            if took {
                g.forget_unit(u);
                self.world.own.remove(&u);
            }
        }
        for (res, x) in [(g.res_m, have[0]), (g.res_e, have[1])] {
            if x >= 1.0 {
                g.send_resource(res, x, to);
            }
        }
        // told while there is a store left to give, once a minute: how long the leader takes to use it
        if g.frame % (60 * FPS as i32) == 0 && have.iter().any(|&x| x >= 1.0) {
            g.log(&format!("[ANV-TEAM] f={} leader={to} left m={:.0} e={:.0}", g.frame, have[0], have[1]));
        }
        true
    }

    /// Hands constructor `u`, just finished in our lab `lab`, to the ally it was built for; whether it went. A team that
    /// has died takes nothing, and the constructor stays ours
    pub fn deliver(&mut self, g: &Game, lab: i32, u: i32, d: &Def) -> bool {
        let Some(given) = self.for_ally.get_mut(&lab).filter(|x| x.first().is_some_and(|x| x.1 == d.id)) else { return false };
        let to = given.remove(0).0;
        self.ally_orders.retain(|o| o.buyer != to);
        order_over(g.ally, to);
        let went = g.send_unit(u, to);
        g.log(&format!("[ANV-TEAM] f={} gave {} #{u} to={to} took={went}", g.frame, d.name));
        if went {
            g.forget_unit(u);
            self.world.own.remove(&u);
        }
        went
    }

    /// A unit came to us from another team: the constructor we ordered, if it is one
    pub fn received(&mut self, g: &Game, u: i32) {
        let def = g.unit_def(u);
        if self.bought.is_some_and(|o| o.def == def) {
            // (what is still owed for it is paid off after: `owed` stays)
            let asked = self.bought.take().map_or(0, |o| o.frame);
            g.log(&format!(
                "[ANV-TEAM] f={} got {} #{u} after={}",
                g.frame, self.def(def).map_or("?", |d| d.name.as_str()), (g.frame - asked) / FPS as i32
            ));
        }
    }

    /// The constructors our allies' labs of lab `d`'s own tier could make us, from the one whose constructors gain us the
    /// most: what `metal` and `energy` buy there. Gives their worth, and the metal and energy they take. What a lab of
    /// that tier of our own is weighed against
    pub fn from_allies(&self, g: &Game, eco: &econ::Eco, d: &Def, metal: f32, energy: f32) -> (f32, f32, f32) {
        if !self.tier_above(d) {
            return (0.0, 0.0, 0.0);
        }
        // at metal's face value, the price on the whole after, as a lab's own output is (`lab_output_value`)
        let price = eco.p_m.max(1.0);
        let face = econ::Eco { p_m: eco.p_m.min(1.0), ..eco.clone() };
        self.ally_labs
            .iter()
            .filter(|l| !self.bought.is_some_and(|o| passed_over(&o, l, g.frame)))
            .filter_map(|l| self.def(l.def).filter(|ld| self.tier_above(ld)).map(|ld| (l, ld)))
            .flat_map(|(l, ld)| ld.options.iter().map(move |&o| (l, ld, o)))
            .filter_map(|(l, ld, o)| self.def(o).filter(|c| c.mobile && c.builder && !c.is_armed()).map(|c| (l, ld, c)))
            .map(|(l, ld, c)| {
                let stream = self.constructor_stream(g, &face, ld, l.at, c, l.wait);
                let (v, m, e) = worth_buying(&stream, c.value(self.defs.e_per_m), [c.cost_m, c.cost_e], metal, energy);
                (v * price, m, e)
            })
            .fold((0.0, 0.0, 0.0), |a, x| if x.0 > a.0 { x } else { a })
    }

    /// The spots our allies' builders are on their way to (`ally_trips`), read once a world read, after our own trips given
    /// up are taken off. One we were on our way to ourselves is ours: no trip of an ally stood there when we set out, so
    /// it set out after us. In v1a98 (4v4, Pinewood Derby) team 3's Commander set out for a spot at 0:21 and team 0's for
    /// the same one at 0:46, which stood there until 1:52 with nothing to build
    pub fn read_trips(&mut self, g: &Game) {
        if self.world.ally_home.is_empty() {
            return;
        }
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        let mine: Vec<(i32, Vec3)> =
            self.claims.iter().filter(|c| self.def(c.0).is_some_and(|d| d.is_mex())).map(|c| (c.2, c.1)).collect();
        TRIPS.with(|t| {
            t.borrow_mut().retain(|x| (x.ally, x.team) != (ally, team) || mine.iter().any(|m| m.0 == x.bid && m.1.d2(&x.at) < 1.0))
        });
        let seen = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyTrips {ally}"), || trips(ally, team, frame))
        };
        let r = g.extractor_radius();
        self.ally_trips = seen
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| Vec3 { x: c[0] as f32, y: 0.0, z: c[1] as f32 })
            .filter(|p| !mine.iter().any(|m| m.1.d2(p) < r))
            .collect();
    }

    /// How often our side's builders die on their way, a second walked, read once a world read (`WayDeaths`): four teams
    /// learn it from each other's dead. Over the trips to extractors of v1a110 to v1a114 the foes we knew of told 132
    /// deaths on the way where 256 happened; with this rate of the whole side 231 (log loss 1.00 to 0.58, 0.63 with each
    /// team's own dead only)
    pub fn read_walks(&mut self, g: &Game) {
        let ally = g.ally;
        let v = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyWalks {ally}"), || walks(ally))
        };
        self.way_deaths = way_deaths(&v);
        // and how long they lived on their jobs, of all four teams' builders too. With each team's own dead only, 48 of
        // the 97 constructors ordered in v1a125, 128, 131 and 133 to 136 were priced as never dying after allies had lost
        // theirs: v1a134's T1 bought a Construction Aircraft at 8:38 at `life=inf`, six of T2's shot down by then
        self.fates = Fates::read(&{
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyFates {ally}"), || lives_told(ally))
        });
        // and how often raids take the side's buildings, learned from all four teams' together the same way
        self.raids.side = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyRaids {ally}"), || raids(ally))
        };
        // and what aircraft took of it, whoever of us lost it
        self.world.air_took = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyAirTook {ally}"), || air_took(ally)).first().map_or(0.0, |&x| x as f32)
        };
        // and what our raids did, of all four teams' together: each team learned alone that a raid brings nothing, so the
        // first of 47 teams was priced at its full worth, and of 162 raids sent to 10:00 in v1a142 to v1a154 four killed
        // what they went for (62 found nothing there, 62 were beaten on the way)
        let did = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyRaidsSent {ally}"), || raids_ended(ally))
        };
        self.army.raid_book = std::array::from_fn(|i| did.get(i).map_or(0.0, |&x| x as f32));
        // and each party on its own, so an army is priced by armies and not by the single units sent before it
        let each = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyParties {ally}"), || raids_each(ally))
        };
        self.army.raid_each = each.chunks_exact(6).map(|e| std::array::from_fn(|i| e[i] as f32)).collect();
        // and what our scouts' looks did: each team learned alone how long a scout lives there, so each sent its first as
        // one that can't die. In nine 4v4s (v1a148 to v1a156) 123 scouts went by 8:00 and 108 were dead within two
        // minutes, 6,425 of the 14,796 metal lost in fighters
        let did = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyScoutsSent {ally}"), || scouts_ended(ally))
        };
        self.army.scout_book = std::array::from_fn(|i| did.get(i).map_or(0.0, |&x| x as f32));
        self.read_guards(g);
    }

    /// What of our allies' stands ready to fight and where, read once a world read (`ally_clumps`, `ally_towers`): their
    /// fighters as they tell them, no question to the engine, and their armed buildings among those we know. A raid on
    /// our building was weighed against our own team alone (`lab_held`), so ground our allies hold read as lost
    fn read_guards(&mut self, g: &Game) {
        if self.world.ally_home.is_empty() {
            return;
        }
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        fighters_are(ally, team, frame, &self.own_lists().clumps);
        let told = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyFighters {ally}"), || fighters(ally, team, frame))
        };
        let clumps = told.as_chunks::<4>().0.iter();
        self.ally_clumps =
            clumps.map(|c| (Vec3 { x: c[1] as f32, y: 0.0, z: c[2] as f32 }, c[0] as i32, c[3] as u32)).collect();
        let armed = |k: i32| self.def(k).is_some_and(|d| !d.mobile && d.is_armed() && d.range_ground > 0.0);
        self.ally_towers = self.world.ally_bld.values().filter(|b| armed(b.0)).map(|b| (b.1, b.0)).collect();
    }

    /// Tells our allies the looks we made and the place our scout is on its way to, each for as long
    /// as a plan holds. Told at each world read and at once when a scout is sent, so an ally deciding next in the same frame
    /// knows of it
    pub(super) fn tell_scouts(&mut self, g: &Game) {
        if self.world.ally_home.is_empty() {
            return;
        }
        let f = g.frame;
        let fresh = |at: i32| f - at <= army::REDECIDE_FRAMES;
        let row = |k: f64, p: &Vec3, r: f32, at: i32| [k, p.x as f64, p.z as f64, r as f64, at as f64];
        let a = &self.army;
        let mut rows: Vec<f64> = a.looked.iter().filter(|l| fresh(l.2)).flat_map(|l| row(LOOKED, &l.0, l.1, l.2)).collect();
        if let Some((u, at, sent)) = a.scout {
            let sight = self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.los);
            rows.extend(row(UNDER_WAY, &at, sight, sent));
        }
        SCOUTS.with(|r| tell_rows(r, g.ally, g.team, f, rows));
    }

    /// One scouting for the whole side: allies share their sight, so an ally's look is ours, a place its scout is on its way
    /// to is not looked at by a second one (`Army::ally_scouts`). Where its scout died holds no road of ours: ours starts
    /// elsewhere, and in v1a130 (4v4, Angel Crossing) three teams' first scouts, dead at (4846,5466), (4561,4921) and
    /// (4016,4386) by f=4237, held every road of all four: three teams sent none again, and one of four bases was found by
    /// 10:12 against three by 6:24 in v1a127. Each team kept its own: in v1a129 (4v4, Pinewood Derby) 22 of 37 scouts were sent where an ally's was
    /// still walking to and 13 more where an ally had looked; 28 of the 37 died (v1a128: 26 and 40 of 79, 70 died)
    pub(super) fn read_scouts(&mut self, g: &Game) {
        if self.world.ally_home.is_empty() {
            return;
        }
        self.tell_scouts(g);
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        let told = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyScouts {ally}"), || scouts_told(ally, team, frame))
        };
        let news = scout_news(&told, &self.army.scouts_told);
        self.army.scouts_told = told;
        self.army.ally_scouts = news.under_way;
        for (at, sight, f) in news.looks {
            Self::look_at(&mut self.army.looked, at, sight, f);
        }
    }

    /// Tells our allies which of our fighters are free and which of theirs our hunts, posts and goal call: at each world read,
    /// and the moment a goal is sent (`raid_party`). Told only at the next read, the goal of one army was unknown to the
    /// others weighing theirs in the same frame: T0, T1 and T3 each sent "the side's one goal" with the same 25 units
    /// (v1a202 f=17287: 25, 22 and 21 units, 2,775 metal lost, no building razed)
    pub(super) fn tell_calls(&self, g: &Game) {
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        let a = &self.army;
        let free = a.members.iter().filter(|u| !a.away(u) || a.joined.contains_key(u) || a.lent.contains_key(u)).filter_map(|u| self.world.own.get(u));
        let free = free.flat_map(|o| {
            let on = bound_to(a.joined.get(&o.id).copied().or(a.lent.get(&o.id).map(|l| l.0)), a.post_rid.get(&o.id).map(|p| p.0));
            [o.id as f64, o.def as f64, o.pos.x as f64, o.pos.z as f64, on as f64]
        });
        FREE.with(|r| tell_rows(r, ally, team, frame, free.collect()));
        CALLS.with(|r| tell_rows(r, ally, team, frame, a.calls()));
        // and where each of our fighters is ordered, so an ally knows who is coming to a base (`home_calls`)
        let aims = a.members.iter().filter_map(|u| self.world.own.get(u).zip(self.bound_for(*u)));
        let aims = aims.flat_map(|(o, to)| [o.def as f64, o.pos.x as f64, o.pos.z as f64, to.x as f64, to.z as f64]);
        AIMS.with(|r| tell_rows(r, ally, team, frame, aims.collect()));
        // and our front with who holds it: what an ally's goal that would lend them is charged (`front_without`)
        FRONTS.with(|r| tell_rows(r, ally, team, frame, front_row(&(a.front.get(), self.front_body()))));
    }

    /// Tells our calls (`tell_calls`), and reads whom our allies call of ours.
    /// A call that is new, changed or over opens a hunt round at once (`raid_new`), which sends the units or frees them
    pub(super) fn read_calls(&mut self, g: &mut Game) {
        // our own first, with allies or alone: a goal's wait and a base's call end here. Left out without an ally, no call home
        // ever ended in a 1v1: 61 calls and none over in v1a249, 39 of 78 fighters still called home at 23:23 and 67 of 98 at
        // 25:02, with twice their army and every attack turned down for want of units (owner, 2026-12-30: "can you stop walking
        // your wntire army back to your base?")
        self.goal_allies(g);
        self.hunters_go_in(g);
        self.home_follow(g);
        if self.world.ally_home.is_empty() {
            return;
        }
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        self.tell_calls(g);
        let told = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyCalls {ally}"), || calls_told(ally, team, frame))
        };
        let on = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyOn {ally}"), || on_told(ally, team, frame))
        };
        // one that died since it was told is waited for by nobody
        let on = on.as_chunks::<{ army::ON_ROW }>().0.iter().map(army::Hunter::of_row);
        self.army.ally_on = on.filter(|x| self.world.ally_mob.contains_key(&x.1.id)).collect();
        let mut called = std::collections::BTreeMap::new();
        let mut not_yet = std::collections::BTreeSet::new();
        for r in told.as_chunks::<CALL_ROW>().0.iter().filter(|r| self.world.own.contains_key(&(r[0] as i32))) {
            let met = (r[4] >= 0.0).then_some((Vec3 { x: r[2] as f32, y: 0.0, z: r[3] as f32 }, r[4] as i32));
            // the first ally that calls it has it
            let new = !called.contains_key(&(r[0] as i32));
            called.entry(r[0] as i32).or_insert((r[1] as i32, met));
            if new && r[5] >= 0.0 {
                not_yet.insert(r[0] as i32);
            }
        }
        let who = |m: &std::collections::BTreeMap<i32, (i32, Option<(Vec3, i32)>)>| -> Vec<(i32, i32)> {
            m.iter().filter(|c| super::army::goal_of(c.1 .0).is_none()).map(|(&u, c)| (u, c.0)).collect()
        };
        // a goal's call changes with its place too: the party walks on leg by leg (`lent_step`)
        let goals = |m: &std::collections::BTreeMap<i32, (i32, Option<(Vec3, i32)>)>| -> Vec<(i32, i32, i32, i32)> {
            let to = |c: &(i32, Option<(Vec3, i32)>)| c.1.map_or((0, 0), |p| (p.0.x as i32, p.0.z as i32));
            m.iter().filter(|c| super::army::goal_of(c.1 .0).is_some()).map(|(&u, c)| (u, c.0, to(c).0, to(c).1)).collect()
        };
        self.army.lent_new |= goals(&called) != goals(&self.army.called) || not_yet != self.army.not_yet;
        if who(&called) != who(&self.army.called) {
            self.army.raid_new = true;
        }
        self.army.called = called;
        self.army.not_yet = not_yet;
    }

    /// Where a new lab may stand about: our own home, and once our labs have fallen (`rebuilds`) our allies' homes too,
    /// as a player who lost their base builds up again beside a teammate. Searched about our own home alone, v1a121's T3
    /// weighed every lab for 16 minutes on the ground it had just lost, told 0.00 to stand, where its buildings lived 2
    /// to 178 s; the price picks among them
    pub(crate) fn lab_homes(&self) -> Vec<Vec3> {
        let lost = self.world.deaths.iter().any(|x| x.5 >= 1.0 && self.def(x.0).is_some_and(|d| d.factory && !d.mobile));
        homes(self.home, self.world.ally_home.values().copied(), lost && self.labless())
    }

    /// Builder `u` sets out for a job at `to`: its walk before that one is over. The commander's is not counted: its health
    /// is no other builder's, and its way has its own price (`com_risk_rel`)
    pub fn sets_out(&mut self, g: &mut Game, u: i32, to: Vec3) {
        self.walk_over(g, u, false);
        let Some((at, def)) = self.world.own.get(&u).map(|o| (o.pos, o.def)) else { return };
        let Some(b) = self.def(def).filter(|b| b.speed > 0.0 && !b.commander) else { return };
        let (secs, air) = (self.travel_secs(g, b, at, to), b.flies);
        if secs.is_finite() && secs > 0.0 {
            let from = self.out_of(&at);
            let told = self.way_deaths[air as usize].dies(from, self.out_of(&to), secs);
            self.walking.insert(u, (g.frame, secs, to, told, from));
            // the army weighs an escort for it on its next frame (`Brain::escort`). Left to the round it is weighed up
            // to 10 s into a walk that often lasts 10 to 30
            self.army.escort_new.insert(u);
            let news = &mut self.event_news[super::NEWS_ARMY];
            *news = news.or(crate::cause::now());
        }
    }

    /// Builder `u`'s walk is over, by its next job or its death: the seconds walked are counted, and the death when it was
    /// still out of reach of its job. One that came to its job and dies there is the site's to price (`exposure`), not
    /// the way's. `[ANV-WAY]` closes what was told (`tools/way_close.py`)
    pub fn walk_over(&mut self, g: &mut Game, u: i32, dead: bool) {
        let Some((from, secs, to, told, set_out)) = self.walking.remove(&u) else { return };
        let Some((at, def)) = self.world.own.get(&u).map(|o| (o.pos, o.def)) else { return };
        let Some((reach, air)) = self.def(def).map(|b| (b.build_distance, b.flies)) else { return };
        let gone = (g.frame - from) as f32 / FPS;
        let (job_out, fell_out) = (self.out_of(&to), self.out_of(&at));
        let died = dead && at.d2(&to) > reach;
        let took = if died { gone } else { gone.min(secs) };
        // as far as it came by its walk's own time
        let came = set_out + (job_out - set_out) * (took / secs).min(1.0);
        walked(g.ally, air, took, (set_out, came), died.then_some(fell_out));
        // the walk where it went and the rest at the job, for how long a new constructor would live there (`builder_life`)
        lived(g.ally, air, (took, set_out, came), (gone - took, job_out), dead.then_some(fell_out));
        g.log(&format!(
            "[ANV-WAY] f={} u={u} from={from} secs={secs:.0} walked={took:.0} told={told:.3} died={}",
            g.frame, died as i32
        ));
    }

    /// How far `p` lies on the way from our start (0) to theirs (1)
    pub(crate) fn out_of(&self, p: &Vec3) -> f32 {
        let (ours, theirs) = (p.d2(&self.home), p.d2(&self.enemy_home));
        ours / (ours + theirs).max(f32::EPSILON)
    }

    /// How long a builder like `d` lives on a job at `p`, by what became of the side's no farther out than that (`Fates`)
    pub fn builder_life(&self, d: &crate::defs::Def, p: &Vec3) -> f32 {
        self.fates.life(d.flies, self.out_of(p))
    }

    /// Whether an ally's builder is on its way to the metal spot at `p`
    pub fn ally_going(&self, g: &Game, p: &Vec3) -> bool {
        self.ally_trips.iter().any(|q| p.d2(q) < g.extractor_radius())
    }

    /// Tells our allies what we lack, then sends each of metal and energy that our own jobs never touch to the ally who
    /// gets the most from it. Asked at the end of an economy round, so it is weighed on the plan just made; what was sent
    /// is written off the ally's need at once, so two allies don't fill the same gap. One look a decision round
    /// (`REDECIDE_FRAMES`): the store it changes is read again only then
    pub fn share(&mut self, g: &mut Game) {
        let eco = self.eco(g);
        let span = eco.run_plan.max(1.0) as usize;
        let first = |v: &[f32]| v.iter().take(span).copied().collect::<Vec<f32>>();
        // what we have over a second: thrown away in the forecast, and what of the store no job takes
        let over = (eco.e_thrown.iter().take(span).sum::<f32>() + eco.spare[1]) / span as f32;
        let built = self.world.own.values().filter_map(|o| self.def(o.def)).fold([0.0f32; 2], |a, d| [a[0] + d.cost_m, a[1] + d.cost_e]);
        // our army, and what our labs and turrets add to it before theirs is here
        let (mut power, mut sum, mut kinds) = (0.0f32, [0.0f32; 2], 0.0f32);
        let mut army = 0.0;
        for d in self.world.own.values().filter(|o| o.done).filter_map(|o| self.def(o.def)) {
            if self.is_fighter(d) && d.mobile {
                army += d.cost_m;
            } else if !d.mobile && d.build_speed > 0.0 {
                power += d.build_speed;
                for f in d.options.iter().filter_map(|&f| self.def(f)).filter(|f| d.factory && f.mobile && self.is_fighter(f)) {
                    sum = [sum[0] + f.build_time / f.cost_m.max(1.0), sum[1] + f.cost_e / f.cost_m.max(1.0)];
                    kinds += 1.0;
                }
            }
        }
        let warn = self.meet_secs().min(self.h);
        let has = [in_time(eco.m_cur, eco.m_inc, 0.0, warn), in_time(eco.e_cur, eco.e_inc, eco.e_upkeep, warn)];
        self.can_make = if kinds > 0.0 { can_make(has, power, warn, [sum[0] / kinds, sum[1] / kinds]) } else { 0.0 };
        let holds = army + self.can_make;
        let wants_e = energy_wanted(eco.spare[0], built[1] / built[0].max(1.0), span as f32, self.given_e, over);
        let mine = Need {
            ally: g.ally,
            team: g.team,
            frame: g.frame,
            price: [eco.p_m, eco.p_e],
            gap: [first(&eco.gap_m), first(&eco.gap_e)],
            room: [(eco.m_sto - eco.m_cur).max(0.0), (eco.e_sto - eco.e_cur).max(0.0)],
            sent: [0.0; 2],
            wants_e: wants_e.max(0.0),
            e_sto: eco.e_sto,
            holds,
            m_inc: eco.m_inc,
            gives: self.giving.iter().map(|s| (s.0, s.1)).collect(),
        };
        NEEDS.with(|n| {
            let mut n = n.borrow_mut();
            n.retain(|x| (x.ally, x.team) != (g.ally, g.team) && x.frame <= g.frame);
            n.push(mine);
        });
        hunting(g, self.army.hunt.values().copied().collect());
        self.tell_labs(g, &eco);
        if self.shared_at.is_some_and(|f| g.frame - f < army::REDECIDE_FRAMES)
            || !self.setup.team_ally.iter().any(|(&t, &a)| t != g.team && a == g.ally)
        {
            return;
        }
        self.shared_at = Some(g.frame);
        self.read_labs(g);
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        // our part in the side (`part`): told with our army and what it can still add
        let secs = self.meet_secs();
        let h = self.h - self.guard_h;
        let them = self.enemy_ctx();
        let (theirs, pace) = (them.standing_m, (them.budget_m - them.standing_m).max(0.0));
        let me = Told { secs, h, home: [self.home.x, self.home.z], army, can: self.can_make, warn, asked: self.asked_part };
        let key = format!("Anv_grows {secs} {h} {} {} {army} {} {theirs} {pace} {} {warn}", self.home.x, self.home.z, self.can_make, self.asked_part.map_or(0, |p| if p { 1 } else { -1 }));
        let told = crate::tape::shared(g.id, &key, || part(ally, team, frame, me, theirs, pace));
        (self.guard_h, self.guarded) = match told[..] {
            [_, guards] => (guards as f32, None),
            [_, x, z, n] => (0.0, Some((Vec3 { x: x as f32, y: 0.0, z: z as f32 }, n as f32))),
            _ => (0.0, None),
        };
        // read as the allies' starts are, inside a world read: outside one, the replay told it as a question asked out of
        // turn and parted from the game (the check game of 77475d4)
        let seen = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyNeeds {ally}"), || needs(ally, team, frame))
        };
        // the energy a second they miss, over the time we plan for: what overflows here goes to them (`outdated`)
        let rows = seen.as_chunks::<10>().0;
        self.hold_margin = hold_margin(rows.iter().map(|c| c[8] as f32).chain([holds]), theirs + pace);
        let ours_inc = rows.iter().map(|c| c[9] as f32).sum::<f32>() + eco.m_inc;
        self.hold_later = self.hold_margin + (ours_inc - self.their_m_inc).min(0.0) * (self.h - warn).max(0.0);
        let role = if told.first() == Some(&1.0) { "grows" } else { "arms" };
        g.log(&format!(
            "[ANV-SIDE] f={frame} {role} margin={:.0} later={:.0} theirs={theirs:.0} pace={pace:.0} inc={ours_inc:.0}v{:.0} army={army:.0} can={:.0} secs={secs:.0}",
            self.hold_margin, self.hold_later, self.their_m_inc, self.can_make
        ));
        if role != self.role {
            self.role = role;
            self.grower = role == "grows";
            g.log(&format!(
                "[ANV-ROLE] f={frame} {role} secs={secs:.0} guards_h={:.0} margin={:.0} theirs={theirs:.0} army={army:.0} can={:.0} power={power:.0}",
                self.guard_h, self.hold_margin, self.can_make
            ));
        }
        self.allies_lack_e = rows.iter().map(|c| c[4] as f32 / eco.run_plan.max(1.0) + c[5] as f32).sum::<f32>();
        // what they send us is income like our own (`Eco::e_inc`, the forecast's `e_make`)
        self.given_e = rows.iter().map(|c| c[7] as f32).sum();
        // and what we have over goes to those whose metal stands idle for want of it, as it is made (`stream_on`)
        let wants: Vec<(i32, f32)> = rows.iter().map(|c| (c[0] as i32, c[5] as f32)).collect();
        let was: Vec<i32> = self.giving.iter().map(|s| s.0).collect();
        self.giving = streams(-wants_e, &wants)
            .into_iter()
            .map(|(to, e)| (to, e, rows.iter().find(|c| c[0] as i32 == to).map_or(0.0, |c| c[6] as f32)))
            .collect();
        self.give_floor = eco.e_cur - eco.spare[1];
        let gives: Vec<(i32, f32)> = self.giving.iter().map(|s| (s.0, s.1)).collect();
        if !gives.is_empty() || !was.is_empty() {
            let told: String = gives.iter().map(|s| format!("{:.0}/s to={} ", s.1, s.0)).collect();
            g.log(&format!("[ANV-TEAM] f={frame} stream e={told}over={over:.0} given={:.0} wants={wants_e:.0}", self.given_e));
        }
        NEEDS.with(|n| {
            for a in n.borrow_mut().iter_mut().filter(|a| (a.ally, a.team) == (ally, team)) {
                a.gives.clone_from(&gives);
            }
        });
        self.tell_wish(g, &eco);
        self.buy(g, &eco);
        // what pays an ally's lab this round is not given away as well
        if self.pay(g, [eco.m_cur, eco.e_cur]) || eco.spare.iter().all(|&x| x < 1.0) {
            return;
        }
        for (r, (res, ours)) in [(g.res_m, eco.p_m), (g.res_e, eco.p_e)].into_iter().enumerate() {
            let allies: Vec<(i32, f32, f32)> = seen
                .as_chunks::<10>()
                .0
                .iter()
                .map(|c| (c[0] as i32, c[1 + 2 * r] as f32, c[2 + 2 * r] as f32))
                .collect();
            let Some((to, x)) = gift(eco.spare[r], ours, &allies) else { continue };
            if !g.send_resource(res, x, to) {
                continue;
            }
            NEEDS.with(|n| {
                for a in n.borrow_mut().iter_mut().filter(|a| a.team == to) {
                    a.sent[r] += x;
                }
            });
            let at = allies.iter().find(|a| a.0 == to).copied().unwrap_or_default();
            g.log(&format!(
                "[ANV-TEAM] f={} send {}={x:.0} to={to} price={:.2} ours={ours:.2} lack={:.0} spare={:.0}",
                g.frame, ["m", "e"][r], at.1, at.2, eco.spare[r]
            ));
        }
    }
}

#[cfg(test)]
mod team_tests {
    use super::*;

    /// v1a122: the plans of T0 and T1 for an advanced lab each were older than T3's word of its own
    #[test]
    fn a_planned_advanced_lab_is_weighed_again_once_an_ally_builds_one() {
        assert!(ally_lab_new(false, true, true));
        // the opposite cases: priced with the ally's lab known, no ally has one, no such lab in the plan
        assert!(!ally_lab_new(true, true, true), "it would be thrown away each time it is read");
        assert!(!ally_lab_new(false, false, true));
        assert!(!ally_lab_new(false, true, false));
    }

    /// What a team tells of its free fighters and its calls reaches its allies: not itself, not the other side, and not
    /// once it is older than a plan, as a fallen team's would be
    #[test]
    fn a_call_reaches_the_allies_until_it_is_old() {
        forget();
        CALLS.with(|r| tell_rows(r, 0, 1, 900, vec![7.0, 55.0, 100.0, 200.0, 1500.0, -1.0]));
        assert_eq!(calls_told(0, 2, 930).len(), CALL_ROW);
        assert!(calls_told(0, 1, 930).is_empty(), "its own");
        assert!(calls_told(1, 5, 930).is_empty(), "the other side");
        assert!(calls_told(0, 2, 901 + army::REDECIDE_FRAMES).is_empty(), "a team that tells no more");
        CALLS.with(|r| tell_rows(r, 0, 1, 960, Vec::new()));
        assert!(calls_told(0, 2, 960).is_empty(), "the hunt is over");
        forget();
    }

    /// v1a202 f=17287: a unit one army's goal calls is asked for at once, by the frame it was told in. The opposite cases: a
    /// hunt's call is no goal's, and once the goal is over the unit is asked for no more
    #[test]
    fn a_unit_a_goal_calls_is_that_goals_in_the_same_frame() {
        forget();
        let goal = -1.0 - 31.0;
        CALLS.with(|r| tell_rows(r, 0, 1, 900, vec![7.0, goal, 100.0, 200.0, 1500.0, 9.0, 8.0, 55.0, 100.0, 200.0, 1500.0, -1.0]));
        assert_eq!(goal_calls(&calls_told(0, 2, 900)), [7].into());
        assert!(goal_calls(&calls_told(0, 1, 900)).is_empty(), "its own goal keeps its hands");
        CALLS.with(|r| tell_rows(r, 0, 1, 930, Vec::new()));
        assert!(goal_calls(&calls_told(0, 2, 930)).is_empty(), "the goal is over");
        forget();
    }

    /// An ally's look is taken in once, its scout under way for as long as it is told; the same look told
    /// on after our looks were cleared does not come back, and a team that fell holds no place
    #[test]
    fn a_look_is_taken_in_once_and_a_scout_while_it_walks() {
        forget();
        let first = vec![LOOKED, 100.0, 200.0, 400.0, 900.0];
        SCOUTS.with(|r| tell_rows(r, 0, 1, 900, [first.clone(), vec![UNDER_WAY, 5676.0, 616.0, 450.0, 880.0]].concat()));
        let told = scouts_told(0, 2, 930);
        let news = scout_news(&told, &[]);
        assert_eq!((news.under_way.len(), news.looks.len()), (1, 1));
        assert_eq!(news.looks[0].2, 900);
        // told on: only the walk still counts
        let again = scout_news(&told, &told);
        assert_eq!((again.under_way.len(), again.looks.len()), (1, 0));
        // its scout is dead or there: the place is open
        SCOUTS.with(|r| tell_rows(r, 0, 1, 960, first));
        assert!(scout_news(&scouts_told(0, 2, 960), &told).under_way.is_empty());
        assert!(scouts_told(0, 2, 961 + army::REDECIDE_FRAMES).is_empty(), "a team that fell");
        assert!(scouts_told(0, 1, 960).is_empty(), "its own");
        forget();
    }

    /// Builders that die far out leave the jobs at home as safe as they were; those that die at home, wherever they were
    /// going, make every job deadlier (v1a114 T0: the upgrade inside its own base priced at a front builder's life)
    #[test]
    fn a_home_job_is_not_priced_by_deaths_at_the_front() {
        let mut f = Fates::default();
        f.worked(false, 0.1, 700.0);
        f.fell(false, 0.1);
        for _ in 0..10 {
            f.worked(false, 0.6, 80.0);
            f.fell(false, 0.6);
        }
        assert_eq!(f.life(false, 0.1), 700.0);
        // the front's own dead over the front's own seconds: with the 700 safe ones at home counted in, it read 136
        assert_eq!(f.life(false, 0.6), 80.0);
        // a place nobody has been to is as deadly as the way before it, and the bands between as safe as home
        assert_eq!((f.life(false, 0.9), f.life(false, 0.4)), (80.0, 700.0));
        assert_eq!(f.life(true, 0.6), f32::INFINITY, "no aircraft has died");
        // shot down over our base on the way to a far job: the home jobs are deadly for aircraft now
        f.worked(true, 0.1, 100.0);
        f.worked(true, 0.6, 30.0);
        f.fell(true, 0.1);
        // (farther out is never told safer than nearer home, so its 30 seconds count with them)
        assert_eq!((f.life(true, 0.1), f.life(true, 0.6)), (130.0, 130.0));
        // and more deaths at home shorten life there again
        f.fell(false, 0.1);
        assert_eq!(f.life(false, 0.1), 350.0);
    }

    /// v1a134: T2 had lost its Construction Aircraft to Falcons when T1 bought one as if it never died. A side's teams
    /// learn from each other's dead and from each other's safe hours; the other side's and the ground's stay apart, and
    /// while nobody has lost one, one still lives without end
    #[test]
    fn a_team_learns_how_long_its_allies_builders_lived() {
        forget();
        let life = |ally, air| Fates::read(&lives_told(ally)).life(air, 0.3);
        assert_eq!(life(0, true), f32::INFINITY, "nothing told yet");
        lived(0, true, (0.0, 0.2, 0.2), (300.0, 0.2), None);
        assert_eq!(life(0, true), f32::INFINITY, "none has died");
        lived(0, true, (0.0, 0.2, 0.2), (100.0, 0.2), Some(0.2));
        assert_eq!(life(0, true), 400.0);
        lived(0, true, (0.0, 0.2, 0.2), (200.0, 0.2), None);
        assert_eq!(life(0, true), 600.0, "an ally's safe seconds count too");
        assert_eq!(life(0, false), f32::INFINITY, "none died on the ground");
        assert_eq!(life(1, true), f32::INFINITY, "the other side's");
        forget();
        assert_eq!(life(0, true), f32::INFINITY, "a new game");
    }

    /// v1a121 T3 from 10:18: its labs fell and it looked for a new one on that ground only. A team with a lab, or one that
    /// has not built its first, still looks at home alone (rs163's corner lab)
    #[test]
    fn a_team_whose_labs_fell_looks_beside_its_allies() {
        let at = |x: f32| Vec3 { x, y: 0.0, z: 900.0 };
        let xs = |lost: bool| homes(at(3000.0), [at(6900.0), at(1600.0)].into_iter(), lost).iter().map(|p| p.x).collect::<Vec<_>>();
        assert_eq!(xs(true), [3000.0, 6900.0, 1600.0]);
        assert_eq!(xs(false), [3000.0]);
    }

    /// An ally reads where our fighters stand, we don't read our own back, and what a fallen team told long ago is gone
    #[test]
    fn an_ally_reads_where_our_fighters_stand() {
        let (ally, late) = (77, crate::brain::army::REDECIDE_FRAMES + 1);
        fighters_are(ally, 0, 100, &[(Vec3 { x: 5.0, y: 0.0, z: 6.0 }, 9, 3)]);
        assert_eq!(fighters(ally, 1, 100), [9.0, 5.0, 6.0, 3.0]);
        assert!(fighters(ally, 0, 100).is_empty());
        assert!(fighters(ally, 1, 100 + late).is_empty());
    }

    /// v1a147: a fighter at a post or on a joint hunt is not counted on to come to the line, one in the body is. A hunt may
    /// still call the one posted against the group it answers (`answers_to`)
    #[test]
    fn the_line_counts_only_on_free_allies() {
        // the fronts of two allies told one after another read back as told, one that nobody holds too
        let two: Vec<Front> = vec![((9.0, 3.0, 0.0, 0.0), vec![(7, 1), (8, 2)]), ((5.0, 1.0, 2.0, 4.0), Vec::new())];
        assert_eq!(front_rows(&two.iter().flat_map(front_row).collect::<Vec<_>>()), two);
        assert!(front_rows(&[]).is_empty());
        assert!(comes_free(bound_to(None, None)));
        assert!(!comes_free(bound_to(None, Some(0))) && !comes_free(bound_to(None, Some(7))));
        assert!(!comes_free(bound_to(Some(7), None)) && bound_to(Some(7), Some(9)) == 7);
        // the group's raiders are 7 and 9: who is free, hunts it or is posted against it answers, no other does
        let group = |e: i32| e == 7 || e == 9;
        assert!(answers_to(bound_to(None, None), group) && answers_to(bound_to(Some(7), None), group));
        assert!(answers_to(bound_to(None, Some(9)), group) && !answers_to(bound_to(None, Some(0)), group));
        assert!(!answers_to(bound_to(Some(3), None), group));
    }

    /// v1a109's advanced lab: three allies wish for constructors, and an idle lab counts all of them
    #[test]
    fn a_lab_counts_what_its_allies_would_order() {
        assert_eq!(wished(&[(3000.0, 500.0), (2000.0, 500.0), (0.0, 0.0)], 2000.0, (0.0, 0.0)), 5000.0);
    }

    /// v1a112 T0 8:24: our own metal fills the lab (19.2 a second over 269 s) at 0.34 a metal, and three allies' orders worth
    /// more take its place. Ones worth less than ours take nothing, and none is counted past the lab's time
    #[test]
    fn an_allys_order_takes_the_place_of_our_own_worse_output() {
        let own = (1739.0, 19.2 * 269.0);
        let wish = [(3374.0, 1100.0), (2801.0, 500.0), (303.0, 250.0)];
        let got = wished(&wish, 0.0, own);
        // (the third, at 1.2 a metal, is worth more than ours too)
        assert!((got - (6478.0 - 1739.0 / own.1 * 1850.0)).abs() < 1.0, "{got}");
        assert_eq!(wished(&[(100.0, 1000.0)], 0.0, own), 0.0);
        assert!((wished(&[(2000.0, 1000.0)], 0.0, (0.0, 500.0)) - 1000.0).abs() < 0.01);
    }

    /// A debt is paid over the lab's told wait, ranks by what the constructor is worth, and higher the less is left; past the
    /// wait it is due within a round. One worth little ranks below our own extractor (3.3 a metal)
    #[test]
    fn a_debt_is_paid_by_the_time_the_lab_is_done() {
        let o = Order { worth: 5.0, wait: 200.0, frame: 0, ..order_of(1, 0.5) };
        let (key, draw) = debt(&o, [500.0, 6000.0], [500.0, 6000.0], 0);
        assert!((key - 6.0).abs() < 0.01 && (draw[0] - 2.5).abs() < 0.01 && (draw[1] - 30.0).abs() < 0.01);
        assert!((debt(&o, [250.0, 3000.0], [500.0, 6000.0], 3000).0 - 12.0).abs() < 0.01);
        assert!((debt(&o, [500.0, 6000.0], [500.0, 6000.0], 9000).1[0] - 50.0).abs() < 0.01);
        assert!(debt(&Order { worth: 0.1, ..o }, [500.0, 6000.0], [500.0, 6000.0], 0).0 < 3.3);
    }

    /// A debt to a lab still being built takes what the work above it leaves, not only its even share over the told wait
    /// (v1a147: 1.4 metal a second an ally, and a frame at one constructor's pace). Work worth more keeps its full draw,
    /// and no more is drawn than is owed
    #[test]
    fn a_coming_lab_is_paid_from_all_the_better_work_leaves() {
        let (draw, left) = ([1.4, 20.0], [430.0, 6000.0]);
        assert_eq!(paid_sooner(draw, left, [2.0, 50.0], [9.0, 200.0]), [7.0, 150.0]);
        // better work takes all there is: the even share, as before
        assert_eq!(paid_sooner(draw, left, [12.0, 250.0], [9.0, 200.0]), draw);
        // nearly paid off: what is left, within the round
        assert_eq!(paid_sooner([0.1, 1.0], [20.0, 300.0], [0.0, 0.0], [9.0, 200.0]), [2.0, 30.0]);
    }

    /// A lab that stands late is worth less to our allies, and one that stands at the very end only its constructors' cost.
    /// The opposite: one that stands at once is worth the whole wish, and one soon most of it
    #[test]
    fn a_wish_shrinks_with_the_time_left_and_its_cost_does_not() {
        let w = (2472.0, 1740.0);
        assert!(wish_later(w, 0.27).0 < 0.0);
        assert_eq!(wish_later(w, 0.0).0, -1740.0);
        assert_eq!(wish_later(w, 1.0), w);
        assert!(wish_later((9200.0, 1740.0), 0.85).0 > 7000.0);
    }

    /// The opposite: a lab our own metal keeps busy has no time for them, and one with time for one takes the best
    #[test]
    fn a_lab_with_no_time_left_gains_the_allies_nothing() {
        assert_eq!(wished(&[(3000.0, 500.0)], 0.0, (0.0, 0.0)), 0.0);
        assert_eq!(wished(&[(2000.0, 500.0), (3000.0, 500.0)], 750.0, (0.0, 0.0)), 4000.0);
    }

    /// Each ally's last word counts, never our own, and none after its team has gone silent
    #[test]
    fn a_wish_is_told_to_the_others_and_ends() {
        let w = |team, frame, worth| Wish { ally: 91, team, frame, worth, metal: 500.0 };
        wish(w(1, 300, 10.0));
        wish(w(2, 300, 20.0));
        wish(w(2, 600, 30.0));
        assert_eq!(wishes(91, 1, 600), vec![30.0, 500.0]);
        assert_eq!(wishes(91, 3, 901), vec![30.0, 500.0]);
    }

    // v1a97, 14:00: one team at 0 metal, its jobs short; the others hold 888, 862 and 650 that nothing of theirs uses
    #[test]
    fn a_full_store_goes_to_the_ally_who_is_short() {
        let s = spare(&[888.0, 880.0, 900.0], 888.0, 0.0, 0.0);
        assert_eq!(s, 880.0);
        assert_eq!(gift(s, 1.0, &[(1, 1.0, 0.0), (2, 6.0, 300.0), (3, 2.0, 500.0)]), Some((2, 300.0)));
    }

    // the test game with one leader: every team of the side names the same one, whatever order the teams are read in; the
    // opposite cases: a team of the other side with a lower number never leads ours, and a team alone leads itself
    #[test]
    fn a_side_has_one_leader_of_its_own() {
        assert_eq!(leader([(6, 1), (4, 1), (0, 0), (5, 1)], 1), Some(4));
        assert_eq!(leader([(5, 1), (0, 0), (4, 1), (6, 1)], 1), Some(4));
        assert_eq!(leader([(0, 0), (1, 1)], 1), Some(1));
    }

    // a team whose builders all stand without a plan, 6,052 metal in store and 6,027 of it never touched in its own
    // forecast (T1 of v1a136 at 26:46): the old rule offered only what overflowed
    #[test]
    fn a_store_no_builder_has_a_use_for_is_offered() {
        assert_eq!(spare(&[6052.0, 6027.0, 6100.0], 6052.0, 0.0, 0.0), 6027.0);
        assert_eq!(spare(&[6052.0, 6027.0, 6100.0], 6052.0, 0.0, 2600.0), 3427.0, "what is left past the lab");
    }

    // the opposite cases: metal saved for a job of the plan, or for a next job the forecast doesn't hold; an ally no
    // worse off than we are
    #[test]
    fn a_team_keeps_what_its_own_jobs_need() {
        assert_eq!(spare(&[900.0, 400.0, 0.0, 200.0], 900.0, 0.0, 0.0), 0.0);
        assert_eq!(spare(&[900.0, 910.0], 900.0, 0.0, 2600.0), 0.0, "an advanced lab we wait to pay for");
        assert_eq!(spare(&[900.0, 900.0], 900.0, 60.0, 2600.0), 60.0, "what is thrown away is no one's");
        assert_eq!(gift(500.0, 3.0, &[(2, 3.0, 300.0)]), None);
    }

    // v1a97: team 3 razed while team 0's fighters stood free. The first to go tells the others; a hunt not told again
    // within a round, as when its team died, holds no one back, and no team reads its own or the enemy's
    #[test]
    fn a_raider_one_ally_hunts_is_left_to_it_while_it_does() {
        forget();
        HUNTS.with(|h| h.borrow_mut().push((0, 1, 900, vec![77, 78])));
        assert_eq!(hunted(0, 0, 900), [77.0, 78.0]);
        assert_eq!(hunted(0, 0, 900 + army::REDECIDE_FRAMES), [77.0, 78.0]);
        assert!(hunted(0, 0, 901 + army::REDECIDE_FRAMES).is_empty(), "its team fell");
        assert!(hunted(0, 1, 900).is_empty() && hunted(1, 5, 900).is_empty());
        assert!(hunted(0, 0, 899).is_empty(), "told in a later frame: an earlier game's");
        forget();
        assert!(hunted(0, 0, 900).is_empty());
    }

    // v1a98 (4v4, Pinewood Derby): team 3's Commander set out at f=632 for the spot team 0's was sent to at f=1381. Its
    // allies read the trip while it can still be on its way, and no longer: a Commander dead or stuck holds no spot
    #[test]
    fn a_spot_an_ally_walks_to_is_its_own_until_it_should_be_done() {
        forget();
        let trip = |bid, from, until, x| SpotTrip { ally: 0, team: 3, bid, from, until, at: Vec3 { x, y: 80.0, z: 2608.0 } };
        going(trip(9, 632, 1600, 240.0));
        assert_eq!(trips(0, 0, 1381), [240.0, 2608.0]);
        assert!(trips(0, 0, 1601).is_empty(), "late by its own forecast");
        assert!(trips(0, 3, 1381).is_empty() && trips(1, 5, 1381).is_empty(), "its own, or the enemy's");
        going(trip(9, 1400, 2000, 900.0));
        assert_eq!(trips(0, 0, 1500), [900.0, 2608.0], "sent elsewhere, the first spot is free");
        forget();
        assert!(trips(0, 0, 1500).is_empty());
    }

    /// v1a269: at 4:00 the guards held and growing was right, at 12:00 they didn't and it makes units; what can still be made in time lets
    /// it grow longer, and that hangs on the build power as much as on the metal
    #[test]
    fn the_grower_arms_when_its_side_does_not_hold() {
        assert!(hold_margin([3_137.0, 0.0], 1_599.0) > 0.0);
        assert!(hold_margin([8_206.0, 0.0], 17_783.0) < 0.0);
        let can = |power| can_make([41_597.0, 900_000.0], power, 70.0, [20.0, 12.0]);
        assert_eq!(can(0.0), 0.0, "a full store alone is no army");
        assert_eq!(can(3_000.0), 10_500.0);
        assert!(hold_margin([8_206.0, can(3_000.0)], 17_783.0) > 0.0);
        // el_ql_1 at 1:54: 150 build power, 73 s, its jobs taking all its energy: it can still make what the 90 short needs. Nothing to pay with,
        // nothing made
        let has = [in_time(100.0, 8.0, 0.0, 73.0), in_time(300.0, 110.0, 10.0, 73.0)];
        assert!(can_make(has, 150.0, 73.0, [20.0, 12.0]) > 500.0);
        assert_eq!(in_time(0.0, 20.0, 80.0, 73.0), 0.0);
        assert_eq!(can_make([41_597.0, 1_200.0], 3_000.0, 70.0, [20.0, 12.0]), 100.0, "nor without the energy");
    }

    /// v1a269 at 35:00: 33,000 metal idle beside an ally throwing 12,000 energy a second away. The opposite: one that spends its metal, or
    /// has the energy itself, wants none, and what is short is shared alike
    #[test]
    fn idle_metal_asks_for_the_energy_to_spend_it() {
        let w = energy_wanted(33_000.0, 12.0, 60.0, 0.0, 0.0);
        assert!((w - 6600.0).abs() < 1.0, "{w}");
        assert_eq!(streams(12_000.0, &[(1, w), (2, 0.0)]), [(1, w)]);
        assert_eq!(energy_wanted(0.0, 12.0, 60.0, 0.0, 0.0), 0.0);
        assert_eq!(energy_wanted(33_000.0, 12.0, 60.0, 0.0, 7_000.0), -400.0, "it has enough itself, and 400 to send");
        // el_qk_4, T2: 183 given, 325 over in its forecast, its own idle metal unpaid: it sends nothing
        assert!(streams(-energy_wanted(2_900.0, 8.8, 60.0, 183.0, 325.0), &[(0, 1_100.0)]).is_empty());
        assert_eq!(streams(300.0, &[(1, 400.0), (2, 200.0)]), [(1, 200.0), (2, 100.0)]);
        assert!(streams(0.0, &[(1, 400.0)]).is_empty());
    }

    /// What one sends is told to who gets it, not to the others, and no longer once the sender is silent
    #[test]
    fn a_stream_is_told_to_who_gets_it() {
        forget();
        NEEDS.with(|n| n.borrow_mut().push(Need { ally: 0, team: 0, frame: 900, gives: vec![(1, 500.0)], ..Default::default() }));
        assert_eq!(needs(0, 1, 930)[7], 500.0);
        assert_eq!(needs(0, 2, 930)[7], 0.0);
        assert!(needs(0, 1, 901 + SILENT).is_empty(), "who is silent sends nothing, wants nothing and holds nothing");
        forget();
    }

    // a need is met once, and ends with the seconds it was forecast for (a team that died asks for nothing)
    #[test]
    fn a_need_is_met_once_and_runs_out() {
        let mut n = Need { gap: [vec![10.0; 20], vec![]], room: [1000.0, 0.0], ..Default::default() };
        assert_eq!(n.lacks(0, 0), 200.0);
        assert_eq!(n.lacks(0, 300), 100.0);
        n.sent[0] = 150.0;
        assert_eq!(n.lacks(0, 0), 50.0);
        assert_eq!(n.lacks(0, 30 * 60), 0.0);
    }

    /// Team 2's advanced lab of v1a99, told at `frame`, free in `wait` seconds and making for `making`
    fn lab_of(lab: i32, frame: i32, wait: f32, making: i32) -> AllyLab {
        let at = Vec3 { x: 1232.0, y: 80.0, z: 5655.0 };
        AllyLab { ally: 0, team: 2, frame, lab, def: 7, at, wait, making, room: [900.0, 500.0] }
    }

    /// An order of `buyer` at lab 40, worth `worth` for each metal it costs, told at f=900 of a lab free in 20 s
    fn order_of(buyer: i32, worth: f32) -> Order {
        Order { ally: 0, buyer, holder: 2, lab: 40, def: 9, worth, frame: 900, wait: 20.0, begun: false, left: [400.0, 6900.0], pays: [0.0; 2] }
    }

    // v1a99 (4v4, Salt Reef): five advanced labs, one a team and more, none of them known to an ally as a lab to order at.
    // Allies read a lab standing or coming; not the team itself and not the enemy. A coming one's wait runs down
    #[test]
    fn a_lab_is_told_to_allies_and_its_wait_runs_down() {
        forget();
        labs_are(0, 2, 900, vec![lab_of(40, 900, 20.0, -1), lab_of(0, 900, 60.0, -1)]);
        assert_eq!(labs(0, 1, 900).len(), 20);
        assert_eq!(labs(0, 1, 900)[..3], [2.0, 40.0, 7.0]);
        assert!(labs(0, 2, 900).is_empty() && labs(1, 5, 900).is_empty());
        let later = labs(0, 1, 900 + 70 * 30);
        assert_eq!([later[6], later[16]], [20.0, -10.0], "the standing one's is its own, the coming one is 10 s late");
        labs_are(0, 2, 1200, vec![]);
        assert!(labs(0, 1, 1200).is_empty(), "told again: it has none now");
        forget();
    }

    // v1a135 (4v4, Pinewood) f=14400: team 3's advanced lab was 89% up and its told 63 s were over, so its allies struck it
    // off and began two more. A frame that rises is coming, at the pace it has kept. The opposite: late with no frame, or
    // with one that falls apart, it isn't coming; one not begun yet and not late is
    #[test]
    fn a_late_lab_still_going_up_is_coming() {
        let up = |part, was| crate::world::AllyFrame { part, was, first: 0.0, since: 7200, read: 14400 };
        let left = coming_in(-17.0, Some(&up(0.89, 0.88))).unwrap();
        assert!((left - 29.7).abs() < 0.1, "{left}");
        assert_eq!(coming_in(-17.0, None), None);
        assert_eq!(coming_in(-17.0, Some(&up(0.5, 0.6))), None);
        assert_eq!(coming_in(40.0, None), Some(40.0));
    }

    // an order reaches the team whose lab it is, once a buyer, and is gone when the buyer takes it back
    #[test]
    fn an_order_reaches_the_lab_it_is_for_and_no_other() {
        forget();
        ask_for(order_of(1, 0.5));
        ask_for(order_of(1, 0.7));
        ask_for(order_of(3, 0.2));
        assert_eq!(orders(0, 2, 900).len(), 16, "one order a buyer, the last it gave");
        assert!(orders(0, 0, 900).is_empty() && orders(1, 2, 900).is_empty());
        order_over(0, 1);
        assert_eq!(orders(0, 2, 900)[0], 3.0);
        forget();
    }

    /// An order at its bare worth, every one as long in the yard
    fn worth(o: &Order) -> f32 {
        o.worth
    }

    /// A starved lab makes the constructor its ally pays for before a fighter worth more for its cost that it can't pay
    /// itself: v1a129's lab #5903 at f=25697, a Telchine at 10.9 (828 with its energy, 600 metal) against team 0's order at
    /// 4.79, 2.2 metal a second its own. The Telchine was not done 113 s later. Unpaid, or beside full stores, the fighter stays
    #[test]
    fn an_order_its_ally_pays_for_goes_before_a_fighter_nobody_can_pay() {
        let gives = |yard: Yard, pays: [f32; 2]| {
            let o = Order { pays, ..order_of(0, 4.79) };
            let own = 10.854 * 828.0 / yard.secs(12000.0, [600.0, 4000.0], [0.0; 2]);
            taken(&[o], 40, &[9], own, |o| o.worth * 500.0 / yard.secs(11500.0, o.left, o.pays)).is_some()
        };
        let starved = Yard { power: 600.0, has: [2.2, 400.0] };
        assert!(gives(starved, [7.3, 200.0]), "the ally pays for it");
        assert!(!gives(starved, [0.0; 2]), "the ally pays nothing");
        assert!(!gives(Yard { has: [60.0, 900.0], ..starved }, [7.3, 200.0]), "it pays for its own");
        // what is already paid is no longer waited for
        assert!(starved.secs(11500.0, [0.0, 0.0], [0.0; 2]) < starved.secs(11500.0, [400.0, 6900.0], [7.3, 200.0]));
    }

    /// Behind an ally's constructor the lab takes the next ally's where it brings more than its own best (v1a131 f=28156:
    /// 172 against a Sumo's 10). The opposite: the ally in the yard isn't served twice, an own unit worth more goes
    /// first, and a unit chosen but never begun shuts nobody out
    #[test]
    fn the_unit_behind_an_allys_is_the_best_of_all() {
        let orders = [order_of(2, 710.0), order_of(1, 172.0)];
        let next = |given: &[(i32, i32)], yard, own| {
            let (making, open) = behind(&orders, given, yard);
            (making, taken(&open, 40, &[9], own, |o| o.worth).map(|o| o.buyer))
        };
        assert_eq!(next(&[(2, 9)], Some(9), 10.0), (vec![(2, 9)], Some(1)));
        assert_eq!(next(&[(2, 9)], Some(9), 200.0), (vec![(2, 9)], None));
        assert_eq!(next(&[(2, 9)], None, 10.0), (vec![], Some(2)));
        assert_eq!(next(&[(2, 9)], Some(7), 10.0), (vec![], Some(2)));
    }

    /// The debt told goes with its order: what is left, and what is paid a second
    #[test]
    fn an_order_tells_what_its_buyer_pays() {
        forget();
        ask_for(order_of(1, 0.5));
        debt_is(0, 1, [120.0, 900.0], [6.0, 80.0]);
        debt_is(0, 3, [1.0, 1.0], [1.0, 1.0]);
        assert_eq!(orders(0, 2, 900)[4..], [120.0, 900.0, 6.0, 80.0]);
        forget();
    }

    // the lab makes for the ally whose order is worth most, and only where that beats its own best unit
    #[test]
    fn a_lab_makes_for_an_ally_only_what_beats_its_own() {
        let o = [order_of(3, 0.5), order_of(1, 0.8), order_of(0, 0.8)];
        assert_eq!(taken(&o, 40, &[9], 0.3, worth).map(|o| o.buyer), Some(0));
        assert_eq!(taken(&o, 40, &[9], 0.8, worth), None, "its own is worth as much");
        assert_eq!(taken(&o, 41, &[9], 0.0, worth), None, "another lab");
        assert_eq!(taken(&[order_of(1, 0.0)], 40, &[9], -1.0, worth), None, "a loss is made for no one");
    }

    // an order is begun when its lab builds for its buyer, not for another ally or for itself, and in no other lab
    #[test]
    fn an_order_is_begun_when_its_lab_builds_for_its_buyer() {
        assert_eq!(at_work(&order_of(1, 0.5), &[lab_of(41, 900, 5.0, -1), lab_of(40, 900, 5.0, 1)]), Some(40));
        assert_eq!(at_work(&order_of(1, 0.5), &[lab_of(40, 900, 5.0, -1)]), None, "it builds for its own team");
        assert_eq!(at_work(&order_of(1, 0.5), &[lab_of(40, 900, 5.0, 3)]), None, "it builds for another ally");
        assert_eq!(at_work(&order_of(1, 0.5), &[lab_of(41, 900, 5.0, 1)]), None, "another lab");
    }

    // an order waits while its lab stands; one begun, while its lab still builds it: a constructor that died half built
    // would be waited for as long as the lab stood, since what comes ends the order by itself (`received`)
    #[test]
    fn an_order_begun_stands_only_while_its_lab_builds_it() {
        let begun = Order { begun: true, ..order_of(1, 0.5) };
        assert!(stands(&begun, &[lab_of(40, 900, 5.0, 1)]));
        assert!(!stands(&begun, &[lab_of(40, 900, 5.0, -1)]), "it died half built");
        assert!(stands(&order_of(1, 0.5), &[lab_of(40, 900, 5.0, -1)]), "not begun yet: it waits its turn");
        assert!(!stands(&order_of(1, 0.5), &[lab_of(41, 900, 5.0, 1)]), "the lab is gone");
    }

    // a lab that lets our order wait past what it told, making its own, is no lab to count on: we weigh our own again.
    // One still within its time, or at work on ours, is
    #[test]
    fn a_lab_that_passes_us_over_is_counted_no_more() {
        let late = 900 + 20 * 30 + army::REDECIDE_FRAMES + 1;
        assert!(passed_over(&order_of(1, 0.5), &lab_of(40, late, 5.0, -1), late));
        assert!(!passed_over(&order_of(1, 0.5), &lab_of(40, late, 5.0, -1), late - 1));
        assert!(!passed_over(&order_of(1, 0.5), &lab_of(40, late, 5.0, 1), late), "it makes ours");
        assert!(!passed_over(&order_of(1, 0.5), &lab_of(41, late, 5.0, -1), late), "another lab");
        assert!(!passed_over(&Order { begun: true, ..order_of(1, 0.5) }, &lab_of(40, late, 5.0, -1), late));
    }

    // what an ally's lab is worth beside our own: each constructor more, while it earns its cost and we can pay for it
    #[test]
    fn an_allys_lab_is_worth_the_constructors_we_can_pay_for() {
        let each = [400.0, 6000.0];
        assert_eq!(worth_buying(&[2000.0, 900.0, 300.0], 450.0, each, 5000.0, 50000.0), (2900.0, 800.0, 12000.0));
        assert_eq!(worth_buying(&[2000.0, 900.0], 450.0, each, 500.0, 50000.0), (2000.0, 400.0, 6000.0), "metal for one");
        assert_eq!(worth_buying(&[2000.0, 900.0], 450.0, each, 5000.0, 5000.0), (0.0, 0.0, 0.0), "energy for none");
        assert_eq!(worth_buying(&[400.0], 450.0, each, 5000.0, 50000.0), (0.0, 0.0, 0.0), "it never pays");
    }

    /// An order given while its lab is still being built waits for it there, and the lab takes it the moment it stands: before
    /// a unit of its own worth less, not before one worth more, and never one it can't build (v1a106, the plant idle at
    /// f=24633 with the first order at f=24675)
    #[test]
    fn a_coming_lab_has_its_order_when_it_stands() {
        let early = Order { lab: 0, ..order_of(1, 0.5) };
        assert_eq!(taken(&[early], 40, &[7, 9], -8.0, worth).map(|o| o.buyer), Some(1));
        assert_eq!(taken(&[early], 40, &[7, 9], 0.8, worth), None, "its own is worth more");
        assert_eq!(taken(&[early], 40, &[7], -8.0, worth), None, "it can't build it");
        assert!(stands(&early, &[lab_of(0, 900, 60.0, -1)]), "still being built");
        assert!(stands(&early, &[lab_of(40, 900, 5.0, -1)]), "it stands now");
        assert!(!stands(&early, &[]), "it was lost before it stood");
        assert!(!passed_over(&early, &lab_of(0, 9000, 60.0, -1), 9000), "late, and passing nobody over");
        assert_eq!(at_work(&early, &[lab_of(40, 900, 5.0, 1)]), Some(40), "begun before it was weighed again");
        assert_eq!(at_work(&early, &[lab_of(0, 900, 60.0, -1)]), None);
    }

    /// A constructor is owed for from its order on and paid for once: weighed again, or its lab standing at last, what is
    /// left stays; asked of another team, that one is owed whole
    #[test]
    fn an_order_is_paid_for_once() {
        let (early, price) = (Order { lab: 0, ..order_of(1, 0.5) }, [400.0, 6900.0]);
        let owed = price_left(None, None, &early, price);
        assert_eq!(owed, Some((2, price)), "from the order on");
        let left = Some((2, [100.0, 5000.0]));
        assert_eq!(price_left(Some(&early), left, &order_of(1, 0.5), price), left);
        assert_eq!(price_left(Some(&early), None, &order_of(1, 0.5), price), None, "paid off");
        let other = Order { holder: 3, ..order_of(1, 0.5) };
        assert_eq!(price_left(Some(&early), left, &other, price), Some((3, price)));
    }

    /// An order taken back and asked again owes what was left of it (v1a107 team 3: 86 paid, then 580 owed anew). The
    /// opposite: another team, or another constructor, is owed whole
    #[test]
    fn what_was_sent_for_an_order_taken_back_counts() {
        let (price, left) = ([580.0, 6600.0], [494.0, 1000.0]);
        assert_eq!(due(Some((2, 7, left)), 2, 7, price), left);
        assert_eq!(due(Some((2, 7, left)), 3, 7, price), price);
        assert_eq!(due(Some((2, 7, left)), 2, 8, price), price);
        assert_eq!(due(None, 2, 7, price), price);
    }

    /// v1a115, 7:40: ordering the side's advanced lab silenced the wishes that made it worth ordering, and it was dropped
    /// on the way. A lab only coming leaves them told; one that stands ends them, as orders go to it
    #[test]
    fn a_coming_lab_is_still_wished_for() {
        assert!(still_wished(true, []));
        assert!(still_wished(true, [0]) && still_wished(true, [0, 0]));
        assert!(!still_wished(true, [31330]) && !still_wished(true, [0, 31330]));
    }

    /// v1a252 0:00: a team with no lab yet asks its allies for nothing, its own first plant comes first
    #[test]
    fn a_team_without_a_lab_wishes_for_nothing() {
        assert!(!still_wished(false, []) && !still_wished(false, [0]));
    }

    /// v1a114, 7:35: four teams had lost builders one after another on the way to the same three spots, each priced as if
    /// nobody dies. A side's dead are counted for all its teams and for no other side, a longer walk is the more
    /// dangerous; before anybody died, and in the air when only walkers did, a walk costs nothing
    #[test]
    fn a_side_learns_the_way_from_all_its_dead() {
        forget();
        walked(0, false, 100.0, (0.0, 1.0), None);
        assert_eq!(way_deaths(&walks(0))[0].dies(0.0, 1.0, 121.0), 0.0);
        walked(0, false, 50.0, (0.0, 1.0), Some(0.5));
        walked(1, false, 10.0, (0.0, 1.0), Some(0.5));
        let d = way_deaths(&walks(0));
        assert!((d[0].per - 150.0).abs() < 0.01 && (d[0].pace - 1.0 / 150.0).abs() < 1e-6);
        assert!(d[0].dies(0.0, 1.0, 121.0) > d[0].dies(0.0, 1.0, 10.0) && d[0].dies(0.0, 1.0, 10.0) > 0.0);
        assert_eq!(d[1].dies(0.0, 1.0, 121.0), 0.0);
        assert_eq!(way_deaths(&[])[0].dies(0.0, 1.0, 121.0), 0.0);
        forget();
        assert!(walks(0).iter().all(|&x| x == 0.0));
    }

    /// v1a127: 11 builders of four teams were sent 15 times to the extractor at (4064,4064) in the middle, the walk there
    /// priced as one inside the base. The way to where ours die is dearer than one at home; ground nobody walked reads
    /// between the two, neither safe nor certain death
    #[test]
    fn the_way_to_where_builders_die_is_the_dearer_one() {
        forget();
        for _ in 0..10 {
            walked(0, false, 100.0, (0.0, 0.2), None);
            walked(0, false, 50.0, (0.4, 0.5), Some(0.47));
        }
        let d = way_deaths(&walks(0))[0];
        let (home, front, new) = (d.dies(0.0, 0.2, 10.0), d.dies(0.4, 0.5, 10.0), d.dies(0.8, 0.9, 10.0));
        assert!(front > 2.0 * home && front > new && new > home && home > 0.0, "{home} {new} {front}");
        forget();
    }

    /// v1a145 to v1a153: 90 builders died where 40 were told, in bands beside the deadly ones where nobody had died yet. The
    /// band next to the deaths is nearly as dear as theirs, though walked as often unharmed as home; the opposite: home, far
    /// from them, stays much the safer
    #[test]
    fn the_band_beside_the_deaths_is_not_safe() {
        forget();
        for _ in 0..10 {
            walked(0, false, 100.0, (0.0, 0.04), None);
            walked(0, false, 100.0, (0.61, 0.64), None);
            walked(0, false, 50.0, (0.66, 0.69), Some(0.67));
        }
        let d = way_deaths(&walks(0))[0];
        let (home, beside, front) = (d.rate(0.02), d.rate(0.62), d.rate(0.67));
        assert!(beside > 2.0 * home && front > beside, "{home} {beside} {front}");
        forget();
    }

    /// The later half of the deaths sets the pace: four deaths 1,000 s of walking apart and then four 100 s apart are one in
    /// 100 s, not one in 550; and a side that walks on unharmed is safer again
    #[test]
    fn the_pace_is_that_of_the_later_deaths() {
        forget();
        for secs in [1000.0, 1000.0, 1000.0, 1000.0, 100.0, 100.0, 100.0, 100.0] {
            walked(0, false, secs, (0.0, 0.5), Some(0.3));
        }
        let pace = way_deaths(&walks(0))[0].pace;
        assert!((pace - 0.01).abs() < 1e-6, "{pace}");
        walked(0, false, 1600.0, (0.0, 0.5), None);
        assert!((way_deaths(&walks(0))[0].pace - 0.002).abs() < 1e-6);
        forget();
    }
}

#[cfg(test)]
mod claim_tests {
    use super::claim;

    /// Two AIs that chose the same units in one frame: the first has them, the second none of its party, not a part. The
    /// opposites: other units, the first's own next goal, another side, and a second later, when it was told to all, are free
    #[test]
    fn a_unit_goes_to_one_goal() {
        assert!(claim(90, 0, 1000, &[1, 2, 3]));
        assert!(!claim(90, 1, 1000, &[3, 4]));
        assert!(claim(90, 2, 1000, &[4]));
        assert!(claim(90, 0, 1000, &[1]));
        assert!(claim(91, 1, 1000, &[1]));
        assert!(claim(90, 1, 1030, &[3]));
    }
}
