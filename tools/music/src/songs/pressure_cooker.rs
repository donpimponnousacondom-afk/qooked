//! Pressure Cooker: 120 bars at 136 BPM in G# Phrygian. One kick in an enormous dark hall, and a pot that nobody may open.
//!
//! The lid is on and the timer runs. A figure of two notes turns in five sixteenths against the four of the kick, and its upper
//! note climbs one step of the scale every eight bars. When it has reached the octave the timer rings, the valve screams,
//! somebody starts a saw. The robot says "open", and the ladder that took sixty-four bars to climb falls down in two, again
//! and again.
//!
//! Five rules hold it together:
//! - Four bars are sixty-four sixteenths. Threes, fours and fives that begin together meet again on the sixtieth, the last
//!   beat of the fourth bar. There the lid jumps.
//! - The stab walks: first beat of the first bar, second of the second, third, fourth. That is five beats each time. Then it
//!   walks back, three beats at a time. So it is never where it was, and still everybody can count it.
//! - Under the lid everything is dull, narrow and quiet, and only the steam gets out. Every section brings one new thing: it
//!   stands in front for four bars and then steps back.
//! - Nobody claps on two and four before the lid is off.
//! - The floor stays on G# until the last drop. There it moves: G#, B, A, G#, two bars each.
//!
//! Every section has a letter, and what a track plays there has the same one.
//!
//!     A  bars   1-  8  lid on     b2  the timer runs, the robot says the name into the empty hall
//!     B  bars   9- 16  water      b3  pots in threes, steel on steel
//!     C  bars  17- 24  bubbles    4   the open hat between the beats
//!     D  bars  25- 32  tritone    b5  no hats, an anvil, the motif of the album on pans; the first stop
//!     E  bars  33- 40  steam      5   the hall begins to roar, hats in sixteenths, claps that walk with the stab
//!     F  bars  41- 48  valve      b6  a second voice in threes; "do not open"
//!     G  bars  49- 56  red        b7  a drummer: toms in threes, a ride
//!     H  bars  57- 64  full       8   behind the lid one hears the riff already; the timer rings
//!     W  bars  65- 72  whistle    no floor: the motif on big pans, three times, each time twice as fast; "open"
//!     O  bars  73- 80  lid off    the ladder falls, bass and lead together, three times; the motif brings it home
//!     P  bars  81- 88  lid off    they climb in threes and fall again, a drummer beside them
//!     S  bars  89- 96  the saw    the chainsaw plays the figure by itself
//!     R  bars  97-104  boiling over: the floor moves, the ladder falls in the bass, and the lead sings above it
//!     T  bars 105-112  over the rim: a ride, a choir, and a hoover under the tune; at the end it hangs a semitone too high
//!     Z  bars 113-120  steam out  the figure climbs down, a step per bar; the lid lands, somebody winds up the timer
use super::prelude::*;
use crate::desk::Bus;
use palette::{drummer, kicks, kitchen, moves, riff, synth as syn, voice};

const BPM: f64 = 136.0;
/// Straight: threes and fives against the four swing enough.
const SWING: f64 = 0.5;
/// G#1, the root. The kick, its rumble and every blow are tuned to it.
const ROOT: f64 = 32.0;
/// The eight sections under the lid.
const CLIMB: [&str; 8] = ["A", "B", "C", "D", "E", "F", "G", "H"];
/// The upper note of the figure in each of them, in two octaves: the lower one growls, the higher one can be followed. The
/// tritone does not belong to the scale.
const LADDER: [&str; 8] = ["A2,A3", "B2,B3", "C#3,C#4", "D3n,D4n", "D#3,D#4", "E3,E4", "F#3,F#4", "G#3,G#4"];
/// The motif of the album, 1 1 b3 b2 1 b5: its places in sixteenths and its notes, for pans.
const MOTIF: [(f64, f64); 6] = [(0.0, 56.0), (3.0, 56.0), (6.0, 59.0), (8.0, 57.0), (11.0, 56.0), (14.0, 62.0)];

/// Up the ladder in threes, two bars, and the second time a step over the rim.
const CLIMBS: &str = "Ab1!:2 . A1:2 . B1!:2 . Db2:2 . D2!:2 . Eb2:2 . E2!:2 . Gb2:2 . Ab2!_:5 .:3";
const CLIMBS_OVER: &str = "Ab1!:2 . A1:2 . B1!:2 . Db2:2 . D2!:2 . Eb2:2 . E2!:2 . Gb2:2 . Ab2!:2 . A2!_:4 .";
/// The motif of the album and its way home, 5 b5 b3 b2. The root is the first note of whatever comes next.
const HOME: &str = "Ab1!:2 . Ab1:2 . B1!:2 A1!:2 . Ab1:2 . D2!:2  Eb2!:2 . D2:2 . B1!:2 A1!:2 .:6";
/// The last time it does not come home: it hangs a semitone above.
const HANGS: &str = "Ab1!:2 . Ab1:2 . B1!:2 A1!:2 . Ab1:2 . D2!:2  Eb2!:2 . D2:2 . B1!:2 A1!_:7 .";
/// The tune of the last drop, six bars, two on each floor: a wail on the fifth and an answer that stays open. It rises where
/// the ladder below it falls. Then it joins the bass for the motif.
const TUNE: &str = "Eb4!:6 E4!~:2 Eb4~:6 .:2  Db4!:3 Eb4~:3 B3~:2 Db4!:6 .:2 \
                    Gb4!~:6 Ab4!~:2 Gb4~:6 .:2  E4!:3 Gb4~:3 Eb4~:2 E4!:6 .:2 \
                    E4!:6 Gb4!~:2 E4~:6 .:2  Db4!:3 E4~:3 B3~:2 Db4!:6 .:2";

/// A line two octaves higher, where the lead doubles the bass.
fn higher(line: &str) -> String {
    let word = |w: &str| match w.find(|c: char| c.is_ascii_digit()) {
        Some(at) if !w.starts_with('.') => {
            let octave = w[at..=at].parse::<u32>().unwrap_or(1) + 2;
            format!("{}{octave}{}", &w[..at], &w[at + 1..])
        }
        _ => w.into(),
    };
    line.split_whitespace().map(word).collect::<Vec<_>>().join(" ")
}

/// The figure with the lid off: in every five the foot, and three sixteenths later the next step down. Six steps and an end
/// of two sixteenths are two bars. That is the hook. The first line is for the bass, the second for the lead, which leaves
/// out the feet, so that one hears the ladder by itself.
fn falls(foot: &str, steps: &str, end: &str) -> [String; 2] {
    let (mut bass, mut lead) = (String::new(), String::new());
    for (i, step) in steps.split_whitespace().enumerate() {
        let hard = if i % 2 == 0 { "!" } else { "" };
        bass += &format!("{foot}{hard}:2 . {step}{hard} . ");
        lead += &format!(".:3 {}{hard}:2 ", higher(step));
    }
    [bass + end, lead + &higher(end)]
}

/// Four bars of strokes, one on every `n`th sixteenth from `from` on. The last is the sixtieth, where three, four and five
/// meet. The forces take turns.
fn every(n: usize, from: usize, forces: &str) -> String {
    let forces: Vec<char> = forces.chars().collect();
    let stroke = |i: usize| forces[(i - from) / n % forces.len()];
    (0..64).map(|i| if (from..=60).contains(&i) && (i - from).is_multiple_of(n) { stroke(i) } else { '.' }).collect()
}

/// A row of strokes in the words of the notation.
fn read(row: &str, words: &[(char, &str)]) -> String {
    let word = |c: char| words.iter().find(|w| w.0 == c).map_or(".", |w| w.1);
    row.chars().filter(|c| *c != ' ').map(word).collect::<Vec<_>>().join(" ")
}

/// Such a row for a sampler, whose sound begins at 0.
fn strokes(row: &str) -> String {
    read(row, &[('X', "0!"), ('x', "0v92"), ('o', "0v66"), ('g', "0v44"), ('|', "|")])
}

/// Four bars of the figure in fives: the low note, and after three sixteenths the high one. Before every step of the stab, and
/// before the lid jumps, it holds its breath.
fn fives(high: &str) -> String {
    let all = "G#2!:2 . * .  G#2:2 . *! .  G#2v70 . . * .  .:3 *v64 . \
               G#2!:2 . *! .  G#2v80:2 . * .  G#2:2 . *! .  .:3 *v64 . \
               G#2!:2 . * .  G#2:2 . *! .  G#2v80 . *v64 *! .  G#2' G#2v60' . . .  .:4";
    spread(high, all)
}

/// The same as it comes back every two bars, six fives and a gap: so it goes with the hook, and just before the lid flies off
/// everybody has learned to count it.
fn learned(high: &str) -> String {
    let all = "G#2!:2 . * .  G#2:2 . *! .  G#2!:2 . * .  G#2v80:2 . *! .  G#2!:2 . * .  G#2:2 . *! .  .:2 \
               G#2!:2 . * .  G#2:2 . *! .  G#2!:2 . * .  G#2v80:2 . *! .  G#2' G#2v60' .:10";
    spread(high, all)
}

/// The same in threes. It seems to run faster.
fn threes(high: &str) -> String {
    let all = "G#2!:2 . * . .  G#2:2 . *! . *v60".to_string() + " G#2!:2 . *! . .  G#2v80:2 . * . .";
    let last = "G#2!:2 . * . .  G#2:2 . *! . *v60  .:4";
    spread(high, &format!("{all} {all} {last}"))
}

/// Eight bars of the stab on its walk, there and back. The words are the feet of its chords, the last of them after `/`.
/// Without any it stays away.
fn walk(there: &str, back: &str) -> String {
    let there = spread(there, "*!:3 .:13 | .:4 *:3 .:9 | .:8 *:3 .:5 | .:12 *!:3 .");
    let back = match back {
        "" => ".:16 | .:16 | .:16 | .:16".into(),
        feet => spread(feet, "*:3 .:9 *:3 . | .:8 *:3 .:5 | .:4 *:3 .:9 | *:3 .:9 +!:3 ."),
    };
    format!("{there} | {back}")
}

/// What a track plays in section `i` of the climb, eight bars. In the first and in the sixth it stops a bar and a half before
/// the end: there the robot has the hall for itself.
fn hush(i: usize, line: &str) -> String {
    const END: u32 = 104;
    if i != 0 && i != 5 {
        return line.into();
    }
    let (mut at, mut words) = (0, vec![]);
    for word in line.split_whitespace().filter(|w| *w != "|") {
        let long = word.split_once(':').map_or(1, |(_, n)| n.parse().unwrap_or(1));
        if at + long > END {
            break;
        }
        words.push(word);
        at += long;
    }
    format!("{} .:{}", words.join(" "), 128 - at)
}

/// A reel plays while its note is held, and a new piece takes the place of the last one.
fn spool<'a>(s: &'a mut Score, name: &str, bus: Bus, sound: Sound) -> Part<'a> {
    let part = s.play(name, sound).bus(bus).set(inst(sampler::MODE), 1.0);
    part.set(inst(sampler::POLY), 0.0).set(inst(sampler::RELEASE), 0.02)
}

/// A track under the lid, on the way from one section of the climb to another, 0 to 8. `quiet` is its level in the first bar
/// of the song, `loud` just before the lid flies off. What is new comes `near` dB louder and steps back after four bars.
fn under(part: Part<'_>, (from, to): (usize, usize), [quiet, loud]: [f32; 2], near: f32) -> Part<'_> {
    let level = |i: f32| quiet + (loud - quiet) * i / 8.0;
    let open = |i: usize| 4500.0 * 2.4f32.powf(i as f32 / 8.0);
    let (first, last) = (level(from as f32), level(to as f32));
    part.auto(chan(strip::VOLUME), &[(0, first + near), (48, first + near), (64, (first + last) / 2.0), (127, last)])
        .auto(inst(sampler::CUTOFF), &[(0, open(from)), (127, open(to))])
}

/// The same track without the lid.
fn free(part: Part<'_>, loud: f32) -> Part<'_> {
    part.auto(chan(strip::VOLUME), &[(0, loud)]).auto(inst(sampler::CUTOFF), &[(0, 18_000.0)])
}

/// The kick with the lid off, the hard one of the trailer: clean below 110 Hz, and above that whatever a clipper makes of it.
fn open_kick() -> Sound {
    let low = kicks::club(ROOT).low_pass(110.0).eq(95.0, 0.9, 1.5).peak_to(0.0);
    let top = kicks::hard(ROOT).high_pass(110.0).peak_to(0.0).drive(Shape::Clip, 6.0);
    let top = top.eq(330.0, 0.9, -4.0).eq(2600.0, 0.8, 3.0);
    let top = top.map(|t, x| x.map(|v| v * fall((t - 0.04).max(0.0), 0.5))).peak_to(0.0);
    low.add(&top, 0.0, -2.0).cut(0.0, 0.41).fade_out(0.06).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0)
}

/// The lid jumps: steam gets out for a beat, then iron falls back on iron.
fn jump() -> Sound {
    let beat = moves::seconds(1.0, BPM);
    let hiss = kitchen::steam(0.44).cut(0.0, beat).reverse().high_pass(900.0);
    let iron = kitchen::lid(56.0).cut(0.0, 0.42).fade_out(0.3).high_pass(180.0);
    let iron = iron.add(&kitchen::door().high_pass(400.0), 0.0, -3.0).add(&kitchen::chain(), 0.05, -11.0).peak_to(0.0);
    let s = Sound::silence(beat).add(&hiss, 0.0, -13.0).add(&iron.drive(Shape::Tube, 5.0), beat, 0.0);
    s.peak_to(-1.0)
}

/// The lid is in the air. It turns over in threes, up the ladder, from side to side and farther away each time.
fn flies() -> Sound {
    let step = moves::seconds(0.25, BPM);
    [56.0, 57.0, 59.0, 61.0, 62.0, 63.0, 64.0, 66.0, 68.0].iter().enumerate().fold(Sound::silence(0.1), |s, (i, n)| {
        let far = i as f64;
        let turn = kitchen::lid(56.0).speed(2f64.powf((n - 56.0) / 12.0)).low_pass(9000.0 * 0.8f64.powf(far));
        let turn = turn.width(0.4).pan(if i % 2 == 0 { 0.7 } else { -0.7 }).cut(0.0, 5.0 * step).fade_out(3.0 * step);
        s.add(&turn, 3.0 * far * step, -2.6 * far)
    })
}

/// It comes down among the forks, and spins on the floor faster and faster until it lies still, which takes `beats`.
fn lands(beats: f64) -> Sound {
    let all = moves::seconds(beats, BPM);
    let mut rng = Rng::new(17);
    let first = kitchen::hammer(0.45).add(&kitchen::lid(50.0), 0.0, -1.0).add(&kitchen::cutlery(), 0.02, -9.0);
    let mut s = first.peak_to(0.0);
    // The time between two strokes shrinks by the same share each time, so that all of them together take exactly as long.
    const SHARE: f64 = 0.9;
    let mut at = 3.0 * moves::seconds(0.25, BPM);
    let mut gap = (all - at) * (1.0 - SHARE);
    let mut k = 0;
    while gap > 0.012 {
        let way = at / all;
        let edge = sound::take(["lid", "lid_b"][k % 2]).speed(0.66 + 0.2 * way + 0.02 * rng.white());
        let edge = edge.cut(0.0, (2.2 * gap).clamp(0.05, 0.5)).fade_out(1.6 * gap).high_pass(150.0 + 250.0 * way);
        s = s.add(&edge.pan(0.6 * (9.0 * way).sin()), at, -3.0 - 5.0 * way + 1.5 * rng.white());
        (at, gap, k) = (at + gap, gap * SHARE, k + 1);
    }
    s.cut(0.0, all).peak_to(0.0).drive(Shape::Tube, 5.0).space(&ROOM, -10.0).cut(0.0, all).fade_out(0.01).peak_to(-1.0)
}

/// What the hall makes of the rumble when it cannot hold it any more: a growl above the bass, in step with it.
fn roar() -> Sound {
    let s = kicks::rumble(ROOT, BPM).peak_to(0.0).drive(Shape::Tube, 22.0).high_pass(120.0).peak_to(0.0);
    let s = s.drive(Shape::Clip, 14.0).high_pass(125.0).low_pass(700.0).eq(330.0, 0.8, -3.0);
    let far = s.clone().only_space(&ROOM).cut(0.0, s.seconds()).high_pass(200.0).peak_to(0.0);
    s.peak_to(0.0).add(&far, 0.0, -6.0).peak_to(-1.0)
}

/// Every crash of the song: bronze from two rooms at once.
fn crash() -> Sound {
    let s = sound::take("crash_a").add(&sound::take("clash"), 0.0, -2.0).add(&sound::take("crash_b"), 0.004, -4.0);
    s.high_pass(260.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

pub fn song() -> Score {
    let mut s = Score::new("Pressure Cooker", "Techno", BPM, "G#", Scale::Phrygian, (SWING * 1000.0) as u16);

    // Tools -----------------------------------------------------------------------------------------------------------

    let beats = |n: f64| moves::seconds(n, BPM);
    // A reel of thirty-two bars, cut into pieces of equal length. The numbers in its patterns are its bars.
    let reel = |bars: f64, pieces: &[Sound]| {
        let long = beats(4.0 * bars);
        let all = pieces.iter().enumerate().fold(Sound::silence(beats(128.0)), |s, (i, piece)| {
            s.add(&piece.clone().cut(0.0, long), i as f64 * long, 0.0)
        });
        all.cut(0.0, beats(128.0))
    };
    // What is heard once lies on a tape: the beat where it begins, its level, the sound.
    let tape = |parts: &[(f64, f64, Sound)]| {
        parts.iter().fold(Sound::silence(0.1), |s, (beat, by, x)| s.add(x, beats(*beat), *by))
    };

    // The floor -------------------------------------------------------------------------------------------------------

    // Seven bars are alike. Every section has a last bar of its own, and the rumble ends with the last kick.
    let kicks = |last: &str| format!("K {}{last}", "x... x... x... x... | ".repeat(7));
    let hum = |last: &str| format!("{}{last}", "0:16 | ".repeat(7));
    // For the robot everything stops half a bar earlier.
    let kicks_stop = |last: &str| format!("K {}{last} | .... .... .... ....", "x... x... x... x... | ".repeat(6));
    let hum_stops = |last: &str| format!("{}{last} | .:16", "0:16 | ".repeat(6));
    s.kit("Kick", &[(K, kicks::warehouse(ROOT))])
        .mix(-5.0, 0.0, 0.0, 0.0)
        .room(-15.0)
        .pat("A", &[&kicks_stop("x... x... .... ....")])
        .pat("B", &[&kicks("x... x... .... ....")])
        .pat("C", &[&kicks("x... x... x..x ..x.")])
        .pat("D", &[&kicks("x... .... .... ....")])
        .pat("E", &[&kicks("x... x... x... ....")])
        .pat("F", &[&kicks_stop("x... .... .... ....")])
        // Once it plays the figure of three as well.
        .pat("G", &[&kicks("x..x ..x. .x.. x...")]);
    // The last drop: the floor moves every two bars, up a third, down to the semitone, home. With the motif of the album the kick
    // plays its rhythm.
    let floor = [
        ('0', "x... x... x... x... | x... x... x... x..x"),
        ('3', "x... x... x... x... | x... x... x... x.x."),
        ('1', "x... x... x... x... | x... x... x... x..x"),
        ('0', "x..x ..x. x..x ..x. | x..x ..x. x... ...."),
    ];
    let steps = floor.map(|f| f.1).join(" | ");
    let tuned = floor.map(|(by, bars)| bars.replace('x', &by.to_string())).join(" | ");
    s.kit("Kick Open", &[(K, open_kick())])
        .mix(0.0, 0.0, 0.0, 0.0)
        .room(-18.0)
        // It holds its breath where the riff does, and comes back with the lid.
        .pat(
            "O",
            &["K x... x... x... x... | x... x... x... x... | x... x... x... x..x | x... x... .... x.x. \
               | x... x... x... x... | x... x... x... x..x | x... x... x... x... | x... x... .... ...."],
        )
        .pat(
            "P",
            &["K x... x... x... x... | x... x... x... x... | x... x... x... x..x | x... x... x... x.x. \
               | x... x... x... x... | x... x... x... x..x | x... x... x... x... | x... x... x..x ...."],
        )
        .pat("R", &[&format!("K {steps}")])
        .lock(lane(K, drum::TUNE), 0.0, 9.0, &tuned);
    // The rumble of the kick on G#, on A and on B, a bar each. In the deepest octave the kick stands above it, or the floor would
    // push between the beats and not on them.
    let rumbles = tape(&[(0.0, 0.0), (4.0, 1.0), (8.0, 3.0)].map(|(at, by)| (at, 0.0, kicks::rumble(ROOT + by, BPM))));
    spool(&mut s, "Rumble", Bass, rumbles.cut(0.0, beats(16.0)))
        .mix(-15.0, 0.0, 0.0, 0.0)
        .pat("A", &[&hum_stops("0:8 .:8")])
        .pat("B", &[&hum("0:8 .:8")])
        .pat("C", &["0:16"])
        .pat("D", &[&hum("0:4 .:12")])
        .pat("E", &[&hum("0:12 .:4")])
        .pat("F", &[&hum_stops("0:4 .:12")])
        .pat("O", &["0:16 | 0:16 | 0:16 | 0:8 .:4 0:4 | 0:16 | 0:16 | 0:16 | 0:8 .:8"])
        .pat("R", &["0:16 | 0:16 | 16:16 | 16:16 | 8:16 | 8:16 | 0:16 | 0:10 .:6"]);
    let mut growl = spool(&mut s, "Roar", Bass, roar()).mix(-14.0, 0.0, 0.0, 0.0);
    let lines = [("E", hum("0:12 .:4")), ("F", hum_stops("0:4 .:12")), ("G", hum("0:16")), ("H", hum("0:8 .:8"))];
    for (i, (name, line)) in lines.iter().enumerate() {
        let (loud, open) = (-16.0 + 0.6 * i as f32, |i: usize| 200.0 * 1.45f32.powi(i as i32));
        growl = growl
            .pat(name, &[line])
            .auto(chan(strip::VOLUME), &[(0, loud), (127, loud + 0.6)])
            .auto(inst(sampler::CUTOFF), &[(0, open(i)), (127, open(i + 1))]);
    }

    // The cook --------------------------------------------------------------------------------------------------------

    // He plays the figure of three on pots, the figure of five on dull pans, and where they meet he taps the anvil.
    let cook = |lines: &[String], seed: u64| {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        drummer::worn(kitchen::hands(&lines, BPM, SWING, seed), 0.3)
    };
    let timer = format!("T {}", "x.o.".repeat(16));
    let beds = [
        cook(&[timer.clone(), format!("A {}", every(15, 0, "og"))], 1),
        cook(
            &[
                timer.clone(),
                format!("P {}", every(3, 0, "xgog")),
                format!("W {}", "..o...x.".repeat(8)),
                format!("A {}", every(15, 0, "o")),
            ],
            2,
        ),
        cook(
            &[
                timer.clone(),
                format!("P {}", every(3, 0, "XgogxgoX")),
                format!("D {}", every(5, 3, "gog")),
                format!("W {}", "g.o.g.x.".repeat(8)),
                format!("A {}", every(15, 0, "xo")),
            ],
            3,
        ),
        cook(
            &[
                timer.clone(),
                format!("A {}", every(12, 0, "xooxoX")),
                format!("D {}", every(5, 0, "xgog")),
                format!("P {}", every(3, 0, "ogg")),
                format!("R {}", every(5, 3, "gox")),
            ],
            4,
        ),
        cook(
            &[
                timer.clone(),
                format!("P {}", every(3, 0, "XgogxgoX")),
                format!("D {}", every(5, 3, "ogxg")),
                format!("K {}", "g.og.go.g.og.gox".repeat(4)),
                format!("A {}", every(15, 0, "xo")),
            ],
            5,
        ),
        cook(
            &[
                format!("P {}", every(3, 0, "XoxgXogx")),
                format!("D {}", every(5, 0, "xgog")),
                format!("K {}", "x.gog.ogx.gog.o2".repeat(4)),
                format!("C {}", every(12, 0, "goo")),
                format!("A {}", every(15, 0, "Xx")),
            ],
            6,
        ),
        // With the lid off: he keeps the sixteenths going between the claps.
        cook(
            &[
                format!("P {}", "x..xg.x..gx.x.g.".repeat(4)),
                format!("K {}", "g.xog.x.g.xog.xo".repeat(4)),
                format!("D {}", ".g...g.g..g..g.g".repeat(4)),
                format!("F {}", ".".repeat(14).repeat(4) + ".......x"),
            ],
            7,
        ),
        // At the end he puts one thing after the other down.
        cook(&[timer, format!("P {}", every(3, 0, "ogg")), format!("A {}", every(15, 0, "og"))], 8),
    ];
    let mut part = spool(&mut s, "Cook", Drums, reel(4.0, &beds)).mix(-4.0, 0.0, 0.0, 0.0).cave(-24.0);
    const COOK: [f32; 2] = [-4.0, -3.0];
    let turns = [
        "0:64 0:64",
        "4:64 4:64",
        "8:64 8:64",
        "12:64 12:48 .:16",
        "16:64 16:64",
        "20:64 20:40 .:24",
        "20:64 20:64",
        "20:64 20:64",
    ];
    for (i, line) in turns.iter().enumerate() {
        // Pots in threes, then the anvil: they are what is new.
        let near = [0.0, 5.0, 0.0, 4.0, 0.0, 0.0, 0.0, 0.0][i];
        part = under(part.pat(CLIMB[i], &[line]), (i, i + 1), COOK, near);
    }
    part = free(part.pat("P", &["24:64 24:60 .:4"]), -3.0);
    under(part.pat("Z", &["28:64 28:32 .:32"]), (8, 0), COOK, 0.0);

    // The valve: it hisses on the high notes of the figure. That is the only thing that gets out from under the lid, bright and
    // near, so the figure can be followed even where everything else is drowned. Its breath gets longer with the pressure.
    let mut steam = s
        .play("Steam", kitchen::steam(0.5))
        .bus(Drums)
        .set(inst(sampler::SUSTAIN), 0.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::CUTOFF), 18_000.0)
        .mix(-10.0, 0.0, 0.0, 0.0)
        .room(-14.0);
    for (i, name) in CLIMB.into_iter().enumerate() {
        let first = every(5, 3, ["xgog", "xgog", "xoxg", "xgog", "xXog", "xXog", "xXoX", "xXxX"][i]);
        let line = match i {
            ..5 => first + &every(6, 3, "xogo"),
            7 => "...X....x....X....x....X....x...".repeat(4),
            _ => first.repeat(2),
        };
        // The longer the breath, the lower the fader, or it would soon be the loudest thing in the hall.
        let (breath, loud) = (|i: usize| 0.09 * 1.16f32.powi(i as i32), |i: usize| -1.5 - 1.1 * i as f32);
        let line = strokes(&line);
        steam = steam
            .pat(name, &[&hush(i, &line)])
            .auto(chan(strip::VOLUME), &[(0, loud(i)), (127, loud(i + 1))])
            .auto(inst(sampler::DECAY), &[(0, breath(i)), (127, breath(i + 1))])
            .auto(inst(sampler::TUNE), &[(0, i as f32 - 4.0)]);
    }
    // At the end it runs out.
    steam
        .pat("Z", &[&strokes(&every(5, 3, "xogo").repeat(2))])
        .auto(chan(strip::VOLUME), &[(0, -8.0), (127, -1.5)])
        .auto(inst(sampler::DECAY), &[(0, 0.4), (127, 0.09)])
        .auto(inst(sampler::TUNE), &[(0, 3.0), (127, -4.0)]);

    // The drummer -----------------------------------------------------------------------------------------------------

    // Hats need a push into the tape, or only their first millisecond is loud.
    let hats = |lines: &[&str], seed: u64| {
        let s = drummer::play(lines, BPM, SWING, 0.0, seed).high_pass(500.0).peak_to(0.0).drive(Shape::Tanh, 4.0);
        s.high_pass(700.0).peak_to(-1.0)
    };
    let tops = [
        // Water: the closed hat, hardly more than ghosts.
        hats(&["H g.o. g.og g.o. ggo. | g.o. g.og g.o. g.o. | g.o. g.og g.o. ggo. | g.og g.o. ggo. o..."], 1),
        // Bubbles: the open hat between the beats, softly.
        hats(
            &[
                "O ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ....",
                "H g..g o..g g..g o..g | g..g o..g g..g o.gg | g..g o..g g..g o..g | g..g o..g o..g o...",
            ],
            2,
        ),
        // Steam: sixteenths with accents in threes, which move through the bar.
        hats(
            &[
                "H Xgox goxg oxgo xgox | goxg oxgo xgox goxg | oxgo xgox goxg oxgo | xgox goxg oxgo X...",
                "O .... .... .... .... | .... .... .... ...x | .... .... .... .... | .... .... .... ..x.",
            ],
            3,
        ),
        // Valve: both.
        hats(
            &[
                "O ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ....",
                "H xg.o xg.g xo.g xg.o | xg.o xg.g xo.g xgoo | xg.o xg.g xo.g xg.o | xg.o xg.g xo.o x...",
            ],
            4,
        ),
        // Red: a ride.
        hats(
            &[
                "R X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x...",
                "H .g.x .g.g .g.x .gog | .g.x .g.g .g.x .g.o | .g.x .g.g .g.x .gog | .g.x .g.g ogog o...",
            ],
            5,
        ),
        // Lid off.
        hats(
            &[
                "O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ....",
                "H x..g x.og x..g x.gg | x..g x.og x..g xgog | x..g x.og x..g x.gg | x..g x.og xg.g x...",
            ],
            6,
        ),
        // Over the rim: the ride again, without the lid.
        hats(
            &[
                "O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ....",
                "H x.og x.og x.og xgog | x.og x.og x.og xgo2 | x.og x.og x.og xgog | x.og x.og xgog x...",
                "R X.x. x.x. X.x. x.x. | X.x. x.x. X.x. x.x. | X.x. x.x. X.x. x.x. | X.x. x.x. X.x. x...",
            ],
            7,
        ),
    ];
    let mut part = spool(&mut s, "Hats", Drums, reel(4.0, &tops)).mix(-3.0, 0.0, 0.0, 0.0).room(-16.0);
    let turns = [
        (1, "0:64 0:64"),
        (2, "4:64 4:64"),
        (4, "8:64 8:64"),
        (5, "12:64 12:40 .:24"),
        (6, "16:64 16:64"),
        (7, "16:64 16:64"),
    ];
    for (i, line) in turns {
        // New are the hat, the open hat, the sixteenths and the ride.
        let near = [0.0, 3.0, 4.5, 0.0, 3.0, 0.0, 3.0, 0.0][i];
        part = under(part.pat(CLIMB[i], &[line]), (i, i + 1), [-6.5, -8.5], near);
    }
    part = free(part.pat("O", &["20:64 20:64"]), 0.0);
    part = free(part.pat("S", &["4:64 4:64"]), -4.0);
    free(part.pat("T", &["24:64 24:64"]), 0.0);
    // The clap on two and four, and room for the fill.
    s.play("Whip", drummer::whip().drive(Shape::Tanh, 5.0).peak_to(-1.0))
        .bus(Drums)
        .mix(-4.0, 0.0, 0.0, 0.0)
        .room(-15.0)
        .cave(-20.0)
        .pat("O", &[&strokes(&(".... X... .... X... | ".repeat(7) + ".... X... .... ...."))]);
    // Under the lid the claps walk with the stab. Then they stand where claps belong.
    let mut claps = s.play("Claps", drummer::claps()).bus(Drums).mix(-6.0, 0.0, 0.0, 0.0).plate(-16.0).cave(-18.0);
    let walking = "X... .... .... .... | .... x... .... .... | .... .... x... .... | .... .... .... X... \
                   | x... .... .... x... | .... .... x... .... | .... x... .... .... | x... .... .... ....";
    for (i, name) in CLIMB.into_iter().enumerate().skip(4) {
        let near = if i == 4 { 4.0 } else { 0.0 };
        claps = under(claps.pat(name, &[&hush(i, &strokes(walking))]), (i, i + 1), [-9.0, -8.5], near);
    }
    let standing =
        ".... X... .... X..o | .... X... .... X... | ".repeat(3) + ".... X... .... X..o | .... X... .... ....";
    free(claps.pat("O", &[&strokes(&standing)]), -7.0);
    // The kit on a worn record: toms in threes against the climb, then beside the machine.
    let kit = |lines: &[&str], seed: u64| {
        drummer::worn(drummer::play(lines, BPM, SWING, 0.0, seed), 0.35).high_pass(75.0).peak_to(-1.0)
    };
    let (low, high) = (format!("L {}", every(6, 0, "xogo")), format!("T {}", every(6, 3, "ogxg")));
    let drums = [
        kit(&[&low, &high], 1),
        kit(&[&low, &high, &format!("S {}", every(3, 1, "gggogg"))], 2),
        kit(
            &[
                "S ..g. ...g .g.. o..g | ..g. ...g .g.g ..g. | ..g. ...g .g.. o..g | ..g. ...g .g.g o...",
                "K x... ..o. x..o .... | x... ..o. x.o. ..o. | x... ..o. x..o .... | x... ..o. x.o. ....",
                "H X.og x.og X.og x.og | X.og x.og X.og x.g. | X.og x.og X.og x.og | X.og x.og X.og x...",
            ],
            3,
        ),
        kit(
            &[
                "S .g.. ...g .g.g ..og | .g.. ...g gg.g ..g. | .g.. ...g .g.g ..og | ..g. ...g .ggo ....",
                "L x..x ..x. .... .... | x..x ..x. .... ..x. | x..x ..x. .... .... | x..x ..x. .... ....",
                "T .... .... .x.. ..x. | .... .... .x.. .... | .... .... .x.. ..x. | .... .... .x.. ....",
                "R X.x. x.x. X.x. x.x. | X.x. x.x. X.x. x.x. | X.x. x.x. X.x. x.x. | X.x. x.x. X.x. x...",
            ],
            4,
        ),
    ];
    let mut part = spool(&mut s, "Drummer", Drums, reel(4.0, &drums)).mix(-1.0, 0.0, 0.0, 0.0).cave(-22.0);
    part = under(part.pat("G", &["0:64 0:64"]), (6, 7), [-5.0, -3.5], 4.0);
    part = under(part.pat("H", &["4:64 4:48 .:16"]), (7, 8), [-5.0, -3.5], 0.0);
    part = free(part.pat("P", &["8:64 8:56 .:8"]), 1.0);
    free(part.pat("R", &["12:64 12:56 .:8"]), 1.0);
    // Fills by hand, each different, half a bar each.
    let fills = [
        // Bar 8, after the robot: down the stairs.
        vec![(0.0, 'B', -4.0), (3.03, 'T', -7.0), (4.05, 'T', -4.0), (5.95, 'L', -3.0), (7.04, 'F', -1.0)],
        // Bar 16: threes that fall over.
        vec![(0.0, 'T', -2.0), (3.02, 'T', -5.0), (6.0, 'L', -1.0), (7.1, 'S', -11.0)],
        // Bar 24: hardly one.
        vec![(4.0, 'S', -8.0), (5.02, 'S', -13.0), (6.05, 'T', -5.0), (7.0, 'T', -8.0)],
        // Bar 40: a snare that nobody had heard yet.
        vec![(3.06, 'S', -12.0), (4.0, 'S', -3.0), (5.5, 'S', -14.0), (6.04, 'L', -3.0), (6.95, 'F', -1.0)],
        // Bar 48, before the robot has finished its warning: one drum.
        vec![(6.0, 'F', 0.0), (7.05, 'F', -7.0)],
        // Bar 56: a gallop.
        vec![
            (0.0, 'T', -2.0),
            (0.98, 'T', -8.0),
            (2.03, 'L', -3.0),
            (3.0, 'T', -1.0),
            (4.02, 'T', -9.0),
            (5.0, 'L', -3.0),
            (6.05, 'F', 0.0),
        ],
        // Bar 80: he answers the riff.
        vec![
            (0.0, 'S', -1.0),
            (1.04, 'S', -11.0),
            (2.0, 'T', -2.0),
            (3.05, 'T', -5.0),
            (3.98, 'S', -0.5),
            (5.06, 'L', -4.0),
            (6.0, 'F', 0.0),
        ],
        // Bar 88: a flam, and out.
        vec![(0.0, 'S', -2.0), (2.05, 'L', -4.0), (3.0, 'L', -7.0), (3.74, 'S', -10.0), (4.0, 'S', 0.0)],
        // Bar 96: everything he has, and a breath.
        vec![
            (0.0, 'S', -4.0),
            (0.52, 'S', -12.0),
            (1.03, 'S', -8.0),
            (2.0, 'T', -1.0),
            (3.04, 'T', -5.0),
            (4.0, 'L', -1.0),
            (4.55, 'L', -9.0),
            (5.06, 'L', -5.0),
            (5.95, 'F', 0.0),
        ],
        // Bar 104: both hands at once, and once more.
        vec![
            (2.0, 'T', -2.0),
            (2.97, 'T', -8.0),
            (4.0, 'S', -1.0),
            (4.05, 'F', -2.0),
            (5.47, 'S', -12.0),
            (6.0, 'S', -2.0),
            (6.06, 'L', -1.0),
        ],
        // Bar 112: up instead of down.
        vec![(0.0, 'F', -1.0), (1.05, 'F', -6.0), (2.0, 'L', -2.0), (3.03, 'L', -7.0), (4.0, 'T', -1.0)],
    ];
    // They lie on one record with room for sixteen.
    let half = beats(2.0);
    let record = fills.iter().enumerate().fold(Sound::silence(16.0 * half), |s, (i, f)| {
        let one = drummer::worn(drummer::fill(f, 8.0, BPM, 21 + i as u64), 0.3).high_pass(75.0).peak_to(0.0);
        let one = one.eq(2600.0, 0.8, 3.0).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0);
        s.add(&one.cut(0.0, half).fade_out(0.03), i as f64 * half, 0.0)
    });
    let mut part = spool(&mut s, "Fills", Drums, record.cut(0.0, 16.0 * half)).mix(0.0, 0.0, 0.0, 0.0);
    part = part.room(-11.0).cave(-17.0);
    for (k, i) in [0, 1, 2, 4, 5, 6].into_iter().enumerate() {
        part = under(part.pat(CLIMB[i], &[&format!(".:120 {}:8", 2 * k)]), (i, i + 1), [2.0, 2.0], 0.0);
    }
    for (k, name) in ["O", "P", "S", "R", "T"].into_iter().enumerate() {
        part = free(part.pat(name, &[&format!(".:120 {}:8", 12 + 2 * k)]), 2.0);
    }

    // Bass ------------------------------------------------------------------------------------------------------------

    // The hook, for the bass and for the lead: the ladder falls on G#. The second time it hangs on the tritone, and then there is
    // half a bar of nothing.
    let ladder = "Ab2 Gb2 E2 Eb2 D2 Db2";
    let [hook, hook_lead] = falls("Ab1", ladder, "B1!~ A1!~");
    let [stops, stops_lead] = falls("Ab1", "Ab2 Gb2 E2 Eb2", "D2!_:4 .:8");
    // And on the three floors of the last drop, each time from a step above its foot.
    let floors = [
        falls("Ab1", ladder, "Ab1!' A1!'"),
        falls("B1", "B2 A2 Ab2 Gb2 E2 Eb2", "Db2!~ B1!~"),
        falls("A1", "A2 Ab2 Gb2 E2 Eb2 Db2", "B1!~ A1!~"),
    ];
    let floors = floors.map(|[bass, _]| bass).join(" ");
    let first = format!("{hook} {stops} {hook} {HOME}");
    let then = format!("{CLIMBS} {hook} {CLIMBS_OVER} {HOME}");
    let (moves, hangs) = (format!("{floors} {HOME}"), format!("{floors} {HANGS}"));
    // The floor belongs to the kick and its rumble, so all riffs stay above it.
    let line = |bars: &str, open: f64| riff::bass(bars, BPM, SWING, open).high_pass(85.0).peak_to(0.0);
    let inside = line(&first, 0.3).low_pass(700.0).mono().peak_to(0.0).drive(Shape::Tube, 6.0).peak_to(-1.0);
    s.play("Riff, inside", inside)
        .bus(Bass)
        .mix(-9.0, 0.0, 0.0, 0.0)
        .cave(-18.0)
        .pat("H", &["0:128"])
        .auto(inst(sampler::CUTOFF), &[(0, 180.0), (64, 380.0), (127, 1100.0)]);
    let outside = line(&[first, then, moves, hangs].join(" "), 1.0).eq(320.0, 0.7, -3.0).peak_to(0.0);
    spool(&mut s, "Riff", Bass, outside.drive(Shape::Tanh, 6.0).peak_to(-1.0))
        .mix(-1.5, 0.0, 0.0, 0.0)
        .eq(0.0, 0.0, 1.5)
        .room(-20.0)
        .pat("O", &["0:128"])
        .pat("P", &["8:128"])
        .pat("R", &["16:128"])
        .pat("T", &["24:128"])
        // Only a push: two steps of the ladder lie under the snare, and one wants to hear them.
        .duck("Whip", -22.0, 2.0, 0.06);
    // The chainsaw by itself: the figure in fives, and holes in which one hears the hall.
    voice::saw_riff(&mut s, "Saw riff")
        .mix(-4.0, 0.0, 0.0, 0.0)
        .set(inst(sampler::RESONANCE), 0.25)
        .fx(Filter, &[("type", 2.0), ("cutoff", 110.0), ("resonance", 0.0)])
        .cave(-16.0)
        .pat(
            "S",
            &["G#1!:3 G#2!:2 G#1:3 F#2:2 G#1!:3 E2!:2 .:5 G#1!:3 D#2!:2 G#1:3 D2n:2 G#1!:3 C#2!:2 .:5 \
               G#1!:3 B1!:2 G#1:3 A1:2 G#1!:3 A1!:2 .:5 .:4 \
               G#1!:3 G#2!:2 G#1:3 F#2:2 G#1!:3 E2!:2 .:5 G#1!:3 D#2!:2 G#1:3 D2n:2 G#1!:3 C#2!:2 .:5 \
               G#1!:3 A1!:3 B1!:3 C#2!:3 D2n!:4 .:8"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 700.0), (64, 1500.0), (127, 3200.0)]);

    // Music -----------------------------------------------------------------------------------------------------------

    // The figure. The filter opens a little in every section, where the last one stopped, and the notes get longer. What the
    // filter adds the fader takes away: it is there from the first bar on, and only its colour changes.
    // Under the lid it is narrow, as if it came through a wall.
    let mut figure = syn::sequence(&mut s, "Figure").through(|x, _| x.width(0.4));
    let open = |i: usize| 330.0 * 1.23f32.powi(i as i32);
    let loud = |i: usize| 1.0 - 0.1 * i as f32;
    for (i, high) in LADDER.iter().enumerate() {
        // Once there is a second voice in threes, the figure keeps to its fives.
        let line = match i {
            ..5 => fives(high) + " " + &threes(high),
            7 => learned(high) + " " + &learned(high),
            _ => fives(high) + " " + &fives(high),
        };
        figure = figure
            .pat(CLIMB[i], &[&hush(i, &line)])
            .auto(chan(strip::VOLUME), &[(0, loud(i)), (127, loud(i + 1))])
            .auto(inst(sampler::CUTOFF), &[(0, open(i)), (127, open(i + 1))])
            .auto(inst(sampler::DECAY), &[(0, 0.14 + 0.03 * i as f32)]);
    }
    // At the end it climbs down, a step per bar, and the filter closes again.
    let down: Vec<&str> = LADDER.iter().rev().copied().collect();
    figure
        .pat("Z", &[&spread(&down.join(" "), "G#2!:2 . * . G#2:2 . *! . .:3 *v70 . .")])
        .auto(chan(strip::VOLUME), &[(0, loud(8)), (127, loud(0))])
        .auto(inst(sampler::CUTOFF), &[(0, open(7)), (127, open(0))])
        .auto(inst(sampler::DECAY), &[(0, 0.35), (127, 0.14)]);
    // The second voice, in threes against the five and the four. It gets a new note in every section.
    let mut pluck = syn::pluck_dark(&mut s, "Pluck").mix(-5.0, 0.0, 0.0, 0.0);
    let second = [('X', "D#4v110"), ('b', "B3v104"), ('x', "G#3v104"), ('o', "A3v86"), ('g', "G#3v52")];
    for (i, forces) in ["xgog", "xgobgo", "xgogXgo"].into_iter().enumerate() {
        let open = |i: usize| 700.0 * 1.75f32.powi(i as i32);
        let near = if i == 0 { 3.0 } else { 0.0 };
        pluck = pluck
            .pat(CLIMB[5 + i], &[&hush(5 + i, &read(&every(3, 0, forces).repeat(2), &second))])
            .auto(chan(strip::VOLUME), &[(0, near - 6.0), (48, near - 6.0), (64, -6.0)])
            .auto(inst(sampler::CUTOFF), &[(0, open(i)), (127, open(i + 1))]);
    }
    // The stab on its walk. F# minor with a seventh above G#: nothing in it belongs to the note below it.
    let mut stab = syn::stab_techno(&mut s, "Stab").mix(-4.0, 0.0, 0.0, 0.0).eq(-3.0, 0.0, 2.0).cave(-9.0);
    stab = stab.through(|x, _| x.width(0.5));
    // The first time it does not come back: that is where the robot speaks.
    let feet = [
        ("F#3", ""),
        ("F#3", "C#3/F#3"),
        ("F#3", "F#3/C#3"),
        ("F#3", "G#3/F#3"),
        ("G#3", "F#3/G#3"),
        ("F#3", "C#3/F#3"),
        ("G#3", "F#3/C#3"),
        ("F#3", "G#3/F#3"),
    ];
    for (i, (there, back)) in feet.into_iter().enumerate() {
        let (from, echo) = (900.0 * 1.25f32.powi(i as i32), 0.4 + 0.035 * i as f32);
        stab = stab
            .pat(CLIMB[i], &[&hush(i, &walk(there, back))])
            .auto(inst(sampler::CUTOFF), &[(0, from), (127, from * 1.25)])
            .fx_auto(0, "feedback", &[(0, echo), (127, echo + 0.035)]);
    }
    // With the lid off it has the two holes of the riff for itself.
    stab.pat("O", &[".:16 | .:16 | .:16 | .:8 F#3!:4 .:4 | .:16 | .:16 | .:16 | .:10 G#3!:4 .:2"])
        .auto(chan(strip::VOLUME), &[(0, -1.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 6000.0)])
        .fx_auto(0, "feedback", &[(0, 0.55)])
        .pat("Z", &[&walk("F#3", "C#3/F#3")])
        .auto(inst(sampler::CUTOFF), &[(0, 4000.0), (127, 900.0)])
        .fx_auto(0, "feedback", &[(0, 0.7), (127, 0.4)]);
    // Steel under the stab, from where it gets serious.
    syn::stab_metal(&mut s, "Steel")
        .mix(-12.0, 0.0, 0.0, 0.0)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::RELEASE), 0.12)
        .pat("G", &[&walk("G#2", "G#2/G#2")])
        .auto(inst(sampler::CUTOFF), &[(0, 1500.0), (127, 4000.0)]);
    // The lead: strings, a motor and an amplifier that is too small. It plays the hook with the bass, and in the last drop it
    // leaves the ladder to the bass and sings the tune.
    let home = higher(HOME);
    let sung = [
        format!("{hook_lead} {stops_lead} {hook_lead} {home}"),
        format!("{} {hook_lead} {} {home}", higher(CLIMBS), higher(CLIMBS_OVER)),
        format!("{TUNE} {home}"),
        format!("{TUNE} {}", higher(HANGS)),
    ];
    spool(&mut s, "Lead", Synth, riff::lead(&sung.join(" "), BPM, SWING, 1.25))
        .mix(0.0, 0.0, 0.0, 0.0)
        .room(-17.0)
        .cave(-19.0)
        .pat("O", &["0:128"])
        .pat("P", &["8:128"])
        .pat("R", &["16:128"])
        .auto(chan(strip::VOLUME), &[(0, 1.0)])
        // The second time it makes room for the hoover.
        .pat("T", &["24:128"])
        .auto(chan(strip::VOLUME), &[(0, -0.5)])
        .duck("Whip", -22.0, 2.0, 0.06);
    // The same tune, broad and low, under the lead. It is dry, or the hall would swallow the ladder.
    let tune = TUNE.to_string() + " Ab3!:2 . Ab3:2 . B3!~:2 A3!:2 . Ab3:2 . D4n!~:2  Eb4!~:2 . D4n:2 . B3!:2 A3!~:7 .";
    syn::lead_hoover(&mut s, "Hoover")
        .through(|x, _| x.eq(300.0, 0.7, -3.0).eq(1700.0, 0.7, 3.0))
        .mix(-3.0, 0.0, 0.0, 0.0)
        .plate(-14.0)
        .cave(-16.0)
        .pat("T", &[&tune])
        .duck("Whip", -22.0, 2.0, 0.06);
    syn::bed(&mut s, "Drone", syn::drone(ROOT, 8, BPM))
        .mix(-15.0, 0.0, 0.0, 0.0)
        .pat("A", &["0:128"])
        .auto(chan(strip::VOLUME), &[(0, -20.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 1200.0)])
        .pat("W", &["0:128"])
        .auto(chan(strip::VOLUME), &[(0, -15.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 6000.0)]);
    // Cold strings and voices, where the floor is gone and where it moves.
    syn::pad_cold(&mut s, "Strings")
        .mix(-9.0, 0.0, 0.0, 0.0)
        .pat("W", &["G#2,D#3,G#3:64 A2,E3,A3:48 .:16"])
        .auto(chan(strip::VOLUME), &[(0, -13.0), (111, -9.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 700.0), (111, 5000.0)])
        .pat("R", &["G#3,D#4:32 B3,F#4:32 A3,E4:32 G#3,D#4:26 .:6"])
        .auto(chan(strip::VOLUME), &[(0, -10.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 2500.0), (127, 5000.0)]);
    syn::choir(&mut s, "Choir")
        .mix(-14.0, 0.0, 0.0, 0.0)
        .pat("W", &["G#3:64 A3:48 .:16"])
        .auto(chan(strip::VOLUME), &[(0, -18.0), (111, -13.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 1200.0), (111, 7000.0)])
        .pat("T", &["G#3:32 B3:32 A3:32 G#3:24 .:8"])
        .auto(chan(strip::VOLUME), &[(0, -14.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 7000.0)]);
    // The motif of the album on pans, under the tritone and over the rim.
    let pans = MOTIF.map(|(at, note)| (at, note, -2.0));
    s.play("Pans", kitchen::tune(&pans, 16.0, BPM, 3))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .mix(-4.0, 0.0, 0.0, 0.0)
        .room(-10.0)
        .cave(-13.0)
        .pat("D", &[".:80 0:16 0:16 .:16"])
        .pat("T", &["0:16 .:80 0:16 .:16"]);

    // The robot -------------------------------------------------------------------------------------------------------

    // It speaks three times and always on the same places of the bar: PRES-sure, COOK-er. DO NOT, O-pen. The third time only
    // the end is left, and it is cut off, so that one hears nothing at all before the lid goes.
    let said = |word: &str, pattern: &str, note: f64| voice::chop(word, pattern, BPM, note);
    let words = [
        said("pressure_cooker", "1--2---. 3--4---- ........", 44.0),
        tape(&[(0.0, 0.0, said("do_not", "1--2---.", 44.0)), (2.0, 0.0, said("open", "1--2---- ........", 47.0))]),
        said("open", "1--2--", 47.0).cut(0.0, beats(1.5)).fade_out(0.02),
    ];
    spool(&mut s, "Robot", Voice, reel(4.0, &words))
        .mix(3.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:104 0:24"])
        .pat("F", &[".:104 4:24"])
        .pat("W", &[".:120 8:8"])
        .auto(chan(strip::VOLUME), &[(0, 5.0)]);

    // Effects ---------------------------------------------------------------------------------------------------------

    // The lid jumps where the figures meet, a little harder each time.
    let mut lid = s.play("Lid", jump()).bus(Effects).mix(-3.0, 0.0, 0.0, 0.0).room(-14.0).cave(-14.0);
    let jumps = ".:56 0v110:8 .:56 0!:8";
    for (i, name) in CLIMB.into_iter().enumerate() {
        lid = under(lid.pat(name, &[jumps]), (i, i + 1), [-4.0, -2.5], 0.0);
    }
    lid = free(lid.pat("O", &[jumps]), -4.0);
    under(lid.pat("Z", &[jumps]), (8, 0), [-4.0, -2.5], 0.0);
    s.play("Crash", crash())
        .bus(Effects)
        .mix(-4.0, 0.0, 0.0, 0.0)
        .pat("E", &["0v60:128"])
        .pat("O", &["0!:128"])
        .pat("R", &["0!:64 0v80:64"]);
    s.play("Sear", kitchen::sear()).bus(Effects).mix(-8.0, 0.0, 0.0, 0.0).cave(-14.0).pat("B", &["0:128"]);
    // The way into every section: the valve sings, one step higher each time, longer and nearer. It stops dead on the bar.
    let whistle = |note: f64, n: f64| kitchen::whistle(note, beats(n));
    let ways = [
        tape(&[(14.0, -4.0, kitchen::ratchet(2.0, BPM))]),
        tape(&[(12.0, -4.0, whistle(85.0, 4.0))]),
        tape(&[(12.0, -3.0, whistle(86.0, 4.0)), (14.0, -10.0, kitchen::chain())]),
        tape(&[(8.0, -2.0, whistle(87.0, 6.0)), (13.0, -4.0, kitchen::steam(0.8))]),
        tape(&[(10.0, -2.0, whistle(88.0, 6.0))]),
        tape(&[(4.0, -1.0, whistle(90.0, 4.0))]),
        tape(&[(8.0, -1.0, whistle(92.0, 8.0))]),
        // Time is up.
        tape(&[(12.0, -4.0, kitchen::ring(4.0, BPM))]),
    ];
    let mut part = spool(&mut s, "Ways", Effects, reel(4.0, &ways)).mix(-7.0, 0.0, 0.0, 0.0).cave(-9.0);
    for (i, name) in CLIMB.into_iter().enumerate() {
        part = part.pat(name, &[&format!(".:64 {}:64", 4 * i)]);
    }

    // The lid is on: the first blow of the song.
    let on = tape(&[(0.0, 0.0, kitchen::hammer(1.3)), (0.0, -5.0, kitchen::door()), (0.0, -9.0, kitchen::lid(56.0))]);
    // No floor. The motif on big pans, three times, each time twice as fast: four bars, two, one.
    let mut pans = kitchen::lid(56.0);
    for (from, by) in [(0.0, 4.0), (64.0, 2.0), (96.0, 1.0)] {
        for (at, note) in MOTIF {
            pans = pans.add(&kitchen::pan(note), beats((from + by * at) / 4.0), 0.5 * by - 2.0);
        }
    }
    let boil = kitchen::boil(BPM);
    let pot = (0..3).fold(Sound::silence(0.1), |s, i| s.add(&boil, beats(8.0 * i as f64), 0.0)).fade_in(2.0);
    let screams = tape(&[
        (0.0, 0.0, kicks::boom(ROOT)),
        (0.0, -9.0, moves::horn(ROOT, 8.0, BPM)),
        (0.0, 3.0, pans.space(&CAVE, -8.0)),
        (4.0, -13.0, pot.cut(0.0, beats(24.0))),
        (4.0, -7.0, whistle(93.0, 24.0)),
        // Somebody has had enough and starts a saw.
        (20.0, -7.0, voice::saw_rev(8.0, BPM, ROOT)),
    ]);
    // Everything stops. The hall answers for a beat, then the robot has it for himself.
    let stop = tape(&[(0.0, 0.0, kitchen::hammer(1.0)), (0.0, -3.0, kitchen::door())]);
    let stop = stop.cut(0.0, beats(1.75)).fade_out(0.3);
    let screams = screams.cut(0.0, beats(28.0)).fade_out(0.012).add(&stop, beats(28.0), 0.0);
    // The lid is off. The deepest of the blow belongs to the kick.
    let off = tape(&[
        (0.0, 0.0, moves::blast(ROOT, 2).high_pass(90.0)),
        (0.0, -3.0, flies().space(&CAVE, -8.0)),
        (0.0, -7.0, kitchen::sear()),
    ]);
    // It comes down again, spins until it lies still, and somebody winds up the timer.
    let down = tape(&[
        (0.0, -5.0, kitchen::sear()),
        (8.0, -10.0, kitchen::steam(0.8)),
        (16.0, -13.0, kitchen::steam(0.8)),
        (22.0, 0.0, lands(8.0)),
        (30.0, -3.0, kitchen::ratchet(2.0, BPM)),
    ]);
    spool(&mut s, "Tape", Effects, reel(8.0, &[on, screams, off, down]))
        .mix(-3.0, 0.0, 0.0, 0.0)
        .cave(-18.0)
        .pat("A", &["0:128"])
        .auto(chan(strip::VOLUME), &[(0, -4.0)])
        .pat("W", &["8:128"])
        .auto(chan(strip::VOLUME), &[(0, -8.0)])
        .pat("O", &["16:128"])
        .auto(chan(strip::VOLUME), &[(0, -4.0)])
        .pat("Z", &["24:128"])
        .auto(chan(strip::VOLUME), &[(0, -4.0)]);

    // Desk ------------------------------------------------------------------------------------------------------------

    // The deepest octave belongs to the kick, and it is loud enough by itself. The others need the space above it.
    let drums = s.desk.strip(Drums);
    (drums.drive, drums.glue, drums.gain) = (3.5, 2.0, 1.0);
    let bass = s.desk.strip(Bass);
    (bass.drive, bass.duck, bass.gain) = (3.0, 9.0, 2.0);
    let music = s.desk.strip(Synth);
    (music.drive, music.duck, music.gain) = (2.0, 5.0, 1.0);
    (music.low_cut, music.width) = (85.0, 1.25);
    // The robot brings a sub of its own.
    s.desk.strip(Voice).low_cut = 30.0;
    s.desk.strip(Effects).glue = 0.0;
    // Little glue: the drop shall be louder than the climb.
    (s.desk.sum.glue, s.desk.sum.clip) = (0.8, 3.8);
    // The hall is enormous, but between two kicks one wants to hear how dark it is.
    (s.desk.rooms.cave, s.desk.rooms.duck) = (-2.0, 9.0);

    //                           floor drums   bass music      robot effects
    //                           kck   cok     ins  fig        rob  lid
    //                           |opn  |stm    |rif |plk       |    |crs
    //                           ||rum ||hat   ||saw||stb      |    ||ser
    //                           |||roa|||whp  |||  |||stl     |    |||way
    //                           ||||  ||||clp |||  ||||led    |    ||||tap
    //                           ||||  |||||drm|||  |||||hov   |    |||||
    //                           ||||  ||||||fil||  ||||||drn  |    |||||
    //                           ||||  ||||||| |||  |||||||str |    |||||
    //                           ||||  ||||||| |||  ||||||||cho|    |||||
    //                           ||||  ||||||| |||  |||||||||pan    |||||
    s.scene("Lid on", /*     */ "A-A- AA----A --- A-A---A--- A A--AA");
    s.scene("Water", /*      */ "B-B- BBB---B --- B-B---A--- - B-BB-");
    s.scene("Bubbles", /*    */ "C-C- CCC---C --- C-C---A--- - C-BC-");
    s.scene("Tritone", /*    */ "D-D- DD----- --- D-D---A--D - D--D-");
    s.scene("Steam", /*      */ "E-EE EEE-E-E --- E-E---A--- - EE-E-");
    s.scene("Valve", /*      */ "F-FF FFF-F-F --- FFF---A--- F F-BF-");
    s.scene("Red", /*        */ "G-CG GGG-GGG --- GGGG--A--- - G-BG-");
    s.scene("Full", /*       */ "B-BH HHH-HH- H-- HHHG--A--- - HE-H-");
    s.scene("Whistle", /*    */ "---- ------- --- ------WWW- W ----W");
    s.scene("Lid off", /*    */ "-OO- --OOO-O -O- --O-O----- - OO--O");
    s.scene("Off, climbs", /**/ "-PE- P-OOOPP -P- ----P----- - OO---");
    s.scene("The saw", /*    */ "B-B- --S---S --S ---------- - O----");
    s.scene("Boiling over", /**/ "-RR- P-OOORR -R- ----R--R-- - OR---");
    s.scene("Over the rim", /**/ "-RR- P-TOORT -T- ----TT--TT - OR---");
    s.scene("Steam out", /*  */ "B-B- ZZ----- --- Z-Z---A--- - Z---Z");
    s.song(&[
        (Intro, "Lid on", 8),
        (Main, "Water", 8),
        (Main, "Bubbles", 8),
        (Main, "Tritone", 8),
        (Build, "Steam", 8),
        (Build, "Valve", 8),
        (Build, "Red", 8),
        (Build, "Full", 8),
        (Breakdown, "Whistle", 8),
        (Drop, "Lid off", 8),
        (Drop, "Off, climbs", 8),
        (Main, "The saw", 8),
        (Drop, "Boiling over", 8),
        (Drop, "Over the rim", 8),
        (Outro, "Steam out", 8),
    ]);
    s
}
