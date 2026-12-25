//! Cast Iron: 96 bars at 130 BPM, 2:57. A march in a forge; almost everything is struck: a press, anvils, lids, chains.
//!
//! Two boots walk: the kick on one and three, the press on two and four. Between them the iron plays the rhythm of the
//! soundtrack's motif from the first bar on, 3+3+2+3+3+2: the chain on the fourth sixteenth and on the twelfth, a light
//! anvil on the seventh, a heavy one a tritone lower on the fifteenth. On the first two of these strokes the hook has
//! its note that moves: G, then twice a note that sinks by a step every bar (Db C Bb Ab), then with the boots,
//! left-a-right, G Ab G. The bass plays it, and the pans, low in the mix. What sinks there the crane lifts again: in
//! the second theme the root climbs by a step every bar, on nothing but the strokes between the boots.
//!
//!     bars  1- 8  shift       the gong, boots and iron; the bass behind a door; all stop, the robot says "stay sharp"
//!     bars  9-16  march       a blade is drawn, and the hook begins; after four bars the valves let off steam
//!     bars 17-24  march       the note of the hook climbs instead; more chain, and pots
//!     bars 25-32  iron        two smiths alone with the boots, three against four; a ratchet winds up the crane
//!     bars 33-48  crane       the second theme: five steps up and back, then all eight, with winch, grinder and kettle
//!     bars 49-56  power cut   the pawl slips, the load falls, all runs down; the motif on lids over four bars, a flame
//!     bars 57-64  approach    far down the hall the march comes nearer, humming, and halts: "raw"; a fork falls
//!     bars 65-80  drop two    four on the floor, half a guitar has the hook; then the chainsaw asks and it answers
//!     bars 81-88  everybody   the crane at double speed, a breath, the motif on anvils in bare blows, then at a run
//!     bars 89-96  last shift  the horn of the factory, the hook on the lids alone, the ratchet: into the gong of bar 1
use super::prelude::*;
use crate::dsp::SR;
use palette::{bass, drummer, kicks, kitchen, metal, moves, riff, synth as syn, voice};

const BPM: f64 = 130.0;
/// The machines are nearly straight, the hands roll a little.
const SWING: f64 = 0.52;
const HANDS: f64 = 0.54;
/// G1, the root. The kick and every blow are tuned to it.
const ROOT: f64 = 31.0;
/// The two anvils, a tritone apart as the first and the last note of the motif: G6 on the right, Db6 on the left.
const LIGHT: f64 = 91.0;
const HEAVY: f64 = 85.0;

fn beats(n: f64) -> f64 {
    moves::seconds(n, BPM)
}

/// What is heard once lies on one tape per section: the beat where it begins, its level, the sound.
fn tape(all: &[(f64, f64, Sound)]) -> Sound {
    all.iter().fold(Sound::silence(0.1), |s, (at, by, x)| s.add(x, beats(*at), *by))
}

/// Makes `n` sounds at the same time. One after the other they would take minutes.
fn at_once(n: usize, make: impl Fn(usize) -> Sound + Sync) -> Vec<Sound> {
    let make = &make;
    std::thread::scope(|t| {
        let all: Vec<_> = (0..n).map(|i| t.spawn(move || make(i))).collect();
        all.into_iter().map(|one| one.join().expect("a sound")).collect()
    })
}

/// `n` pieces of one length on one record, one after the other. A pattern names the place where the needle goes down,
/// in thirty-seconds of the whole.
fn record(n: usize, piece: impl Fn(usize) -> Sound + Sync) -> Sound {
    let all = at_once(n, piece);
    let one = all[0].seconds();
    let silence = Sound::silence(one * n as f64);
    all.iter().enumerate().fold(silence, |s, (i, p)| s.add(p, i as f64 * one, 0.0)).cut(0.0, one * n as f64)
}

/// A hand lies on the iron: every stroke keeps its force, but what rings on behind it sinks faster. Between the strokes
/// there has to be air, or the snare has nothing to hit into.
fn damped(s: Sound) -> Sound {
    // How loud it is, and how loud it was a moment ago.
    let (mut now, mut top) = (0.0f64, 0.0f64);
    let (quick, slow) = (fall(1.0 / SR, 0.1), fall(1.0 / SR, 1.4));
    s.map(|_, x| {
        let loud = x[0].abs().max(x[1].abs());
        (now, top) = (loud.max(now * quick), loud.max(top * slow));
        x.map(|v| v * (now / top.max(1e-9)).powf(0.6))
    })
}

/// One needle: a new place on the record ends the last one.
fn needle(p: Part) -> Part {
    p.set(inst(sampler::MODE), 1.0).set(inst(sampler::POLY), 0.0).set(inst(sampler::RELEASE), 0.02)
}

// What is struck ------------------------------------------------------------------------------------------------------

/// The left boot: clean below 115 Hz, and above that whatever a clipper does to it.
fn kick() -> Sound {
    let low = kicks::club(ROOT).low_pass(115.0).lows(55.0, -2.0).eq(105.0, 0.9, 2.5).peak_to(0.0);
    let top = kicks::hard(ROOT)
        .high_pass(115.0)
        .peak_to(0.0)
        .drive(Shape::Clip, 6.0)
        .eq(330.0, 0.9, -4.0)
        .eq(2600.0, 0.8, 3.0);
    let top = top.map(|t, x| x.map(|v| v * fall((t - 0.04).max(0.0), 0.5))).peak_to(0.0);
    low.add(&top, 0.0, -2.0).cut(0.0, 0.4).fade_out(0.06).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0)
}

/// The right boot: the press of the kitchen, with a blow below it that is a little higher than the kick.
fn press() -> Sound {
    let mut o = Osc::default();
    let blow = Sound::new(0.3, |t| {
        o.sine(62.0 + 70.0 * fall(t, 0.09), 0.0) * rise(t, 0.0015) * fall((t - 0.04).max(0.0), 0.35)
    });
    let iron = kitchen::hammer(0.42).high_pass(75.0).eq(260.0, 0.7, 5.0).peak_to(0.0);
    let iron = iron.drive(Shape::Clip, 6.0).peak_to(0.0);
    iron.add(&blow, 0.0, -4.0).peak_to(0.0).drive(Shape::Clip, 4.0).cut(0.0, 0.4).fade_out(0.15).peak_to(-1.0)
}

/// An anvil that sings `note`: of all the tones of the recorded one, that at 1519 Hz is the loudest, half a semitone
/// below G6. A full blow has the same ring, with the edge of the bare steel on it.
fn anvil(note: f64, force: f64) -> Sound {
    let tune = 2f64.powf((note - 90.45) / 12.0);
    let ring = kitchen::anvil(force.min(0.5)).speed(tune);
    if force <= 0.5 {
        return ring;
    }
    ring.add(&kitchen::anvil(force).cut(0.0, 0.07).fade_out(0.05).speed(tune), 0.0, 0.0).peak_to(-1.0)
}

/// Strokes on both anvils, written like the lines of the cook: `L` is the light one, `H` the heavy one, `up` semitones
/// higher than usual.
fn anvils(lines: &[&str], up: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(seed);
    let mut s = Sound::silence(0.0);
    let mut all = 0.0f64;
    for line in lines {
        let (lane, row) = line.split_at(1);
        let (note, side) = if lane == "L" { (LIGHT, 0.5) } else { (HEAVY, -0.5) };
        // A hand on the horn: it must not sing on into the next stroke.
        let steel = [1.0, 0.5, 0.0].map(|force| {
            let hit = anvil(note + up, force).cut(0.0, 0.38).fade_out(0.2).pan(side);
            hit.map(|t, x| x.map(|v| v * fall(t, 0.7)))
        });
        for (i, c) in row.chars().filter(|c| !" |".contains(*c)).enumerate() {
            all = all.max(beats((i + 1) as f64 / 4.0));
            let (steel, force) = match c {
                'X' => (&steel[0], 0.0),
                'x' => (&steel[1], -3.0),
                'o' => (&steel[2], -7.0),
                'g' => (&steel[2], -12.0),
                _ => continue,
            };
            let hit = steel.clone().speed(1.0 + 0.007 * rng.white());
            let late = if force == 0.0 { 0.0 } else { 0.006 * rng.unit() };
            s = s.add(&hit, beats(i as f64 / 4.0) + late, force + rng.white());
        }
    }
    Sound::silence(all).add(&s, 0.0, 0.0).cut(0.0, all)
}

/// The largest lid of the kitchen on the root, one as big as a door an octave below, and the press: a shift begins.
fn gong() -> Sound {
    let s = kitchen::lid(55.0).add(&kitchen::lid(43.0), 0.0, -5.0).add(&kitchen::hammer(1.2), 0.0, -2.0);
    s.peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

/// Bronze from two rooms at once.
fn crash() -> Sound {
    let s = sound::take("crash_a").add(&sound::take("clash"), 0.0, -2.0).add(&sound::take("crash_b"), 0.004, -4.0);
    s.high_pass(260.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

/// Iron on iron, with a bite of the chainsaw in it.
fn bite() -> Sound {
    let iron = anvil(HEAVY, 1.0).add(&sound::take("brake"), 0.0, -2.0).high_pass(300.0).peak_to(0.0);
    let s = voice::saw_hit().cut(0.0, 0.3).fade_out(0.1).high_pass(180.0).peak_to(-2.0).add(&iron, 0.0, 0.0);
    s.peak_to(0.0).drive(Shape::Clip, 4.0).cut(0.0, 0.5).fade_out(0.25).peak_to(-1.0)
}

/// A fork falls on concrete and dances until it lies.
fn fork() -> Sound {
    let bounce = [(0.0, 0.0, 0.0), (0.17, -4.0, 0.9), (0.275, -7.0, -0.4), (0.34, -9.0, 1.7), (0.38, -12.0, 0.6)];
    let s = bounce.iter().enumerate().fold(Sound::silence(0.1), |s, (i, (at, by, tune))| {
        let one = sound::take(["fork_a", "fork_b"][i % 2]).speed(2f64.powf(tune / 12.0));
        s.add(&one, *at, *by)
    });
    s.high_pass(500.0).space(&ROOM, -9.0).peak_to(-1.0)
}

/// Two smiths, eight bars. The heavy anvil strikes every third sixteenth, so it needs three bars to come back to the
/// one; the light one answers, first once, then twice. The second run lies a semitone higher, and at its end both
/// strike where the crane will.
fn smiths() -> Sound {
    let first = [
        "H X..x ..x. .x.. x..x | ..x. .X.. x..x ..x. | .x.. x..X ..x. .x.. | X... .... .... ....",
        "L .... .... .... .... | .... x..o ..x. .o.. | x..o ..x. .o.. x..x | X... .... .... ....",
    ];
    let second = [
        "H X..x ..x. .x.. x..x | ..x. .x.. x..x ..x. | ...X ..X. ...X ..X. | ...X ..X. ...X ....",
        "L .ox. gx.o x.gx .ox. | gx.o x.gx .ox. ox.X | ...X ..X. ...X ..X. | ...X ..X. ...X ....",
    ];
    let s = anvils(&first, 0.0, 41).add(&anvils(&second, 1.0, 43), beats(16.0), 0.0);
    drummer::worn(s, 0.25)
}

/// Half a bar by hand. Capitals are the drums of `drummer::fill`, small letters what lies around in a forge.
fn fill(all: &[(f64, char, f64)], seed: u64) -> Sound {
    let drums: Vec<_> = all.iter().copied().filter(|x| x.1.is_uppercase()).collect();
    let s =
        all.iter().filter(|x| x.1.is_lowercase()).fold(drummer::fill(&drums, 8.0, BPM, seed), |s, (at, what, by)| {
            let hit = match what {
                'a' => anvil(LIGHT, 1.0),
                'b' => anvil(HEAVY, 1.0),
                'c' => kitchen::chop(),
                'd' => kitchen::door(),
                'f' => kitchen::cutlery(),
                'k' => kitchen::chain(),
                _ => kitchen::pan(55.0),
            };
            s.add(&hit, beats(at / 4.0), *by)
        });
    let s = drummer::worn(s, 0.3).high_pass(75.0).peak_to(0.0);
    let s = s.eq(2600.0, 0.8, 2.0).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0);
    s.cut(0.0, beats(2.0)).fade_out(0.03)
}

/// A line for the pans: `55:4!` is G3 for four sixteenths, struck hard, `.` is nothing.
fn pans(line: &str, seed: u64) -> Sound {
    let (mut at, mut all) = (0.0, vec![]);
    for word in line.split_whitespace().filter(|w| *w != "|") {
        let (note, len) = word.trim_end_matches('!').split_once(':').expect("a note and its length");
        if let Ok(note) = note.parse() {
            all.push((at, note, if word.ends_with('!') { 0.0 } else { -3.0 }));
        }
        at += len.parse::<f64>().expect("a length in sixteenths");
    }
    kitchen::tune(&all, at, BPM, seed)
}

// What moves ----------------------------------------------------------------------------------------------------------

/// The machine without current: every stroke comes later than the last, deeper, duller and farther away.
fn run_down() -> Sound {
    let strokes = [(1.0, 'p'), (1.6, 'a'), (2.3, 'k'), (3.25, 'p'), (4.2, 'a'), (5.6, 'p'), (7.0, 'a'), (9.4, 'p')];
    strokes.iter().enumerate().fold(Sound::silence(0.1), |s, (i, (at, what))| {
        let hit = match what {
            'p' => kitchen::hammer(1.0),
            'a' => anvil(HEAVY, 1.0),
            _ => kitchen::chain(),
        };
        let gone = i as f64 / 7.0;
        let hit = hit.speed(0.97 - 0.42 * gone).low_pass(7000.0 * 0.08f64.powf(gone)).peak_to(-1.0);
        let far = hit.clone().only_space(&CAVE).peak_to(-1.0);
        s.add(&hit, beats(*at), -3.0 - 11.0 * gone).add(&far, beats(*at), -9.0 - 3.0 * gone)
    })
}

/// A march that comes nearer: at first the hall answers more than there is, dull and narrow, at the end it stands in
/// front of us.
fn approach(march: Sound) -> Sound {
    let all = march.seconds();
    let hall = march.clone().high_pass(60.0).only_space(&CAVE).cut(0.0, all).low_pass(2200.0).peak_to(0.0);
    let hall = hall.map(|t, x| x.map(|v| v * amp(-6.0 - 11.0 * (t / all).powi(2)) * rise(t, 0.6)));
    let mut f = [[Svf::default(); 2]; 2];
    let near = march.peak_to(0.0).map(|t, x| {
        let p = t / all;
        let open = glide(p.powf(0.7), 300.0, 14_000.0, 1.0);
        let wide = p * p;
        let mid = 0.5 * (x[0] + x[1]);
        [0, 1].map(|c| {
            let v = f[c][0].run(mid + wide * (x[c] - mid), open, 0.7)[0];
            f[c][1].run(v, 1.2 * open, 0.7)[0] * amp(-12.0 * (1.0 - p))
        })
    });
    near.add(&hall, 0.0, 0.0).peak_to(-1.0)
}

pub fn song() -> Score {
    let mut s = Score::new("Cast Iron", "EBM", BPM, "G", Scale::Phrygian, (SWING * 1000.0) as u16);

    // The boots -------------------------------------------------------------------------------------------------------

    s.kit("Kick", &[(K, kick())])
        .mix(-0.5, 0.0, 0.0, 0.0)
        // The last bar of the shift belongs to the robot. While the boots are alone they walk more softly.
        .pat(
            "A",
            &["K X... .... X.x. .... | X... .... X.x. ...x | X... .... X.x. .... | X..x .... X.x. .... \
               | X... .... X.x. .... | X... .... X.x. ...x | X... .... X.x. .... | X... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -3.0)])
        .pat(
            "B",
            &["K X... .... X.x. .... | X... .... X.x. ...x | X... .... X.x. .... | X..x .... X.x. .x.. \
               | X... .... X.x. .... | X... .... X.x. ...x | X... .... X.x. ..x. | X..x .... X... ...."],
        )
        .pat(
            "C",
            &["K X... .... X... .... | X... .... X... .... | X... .... X... .... | X... .... .... .... \
               | X... .... X... .... | X... .... X... ..x. | X... .... X... .... | X... .... X.x. ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -2.5)])
        // Here it takes over the strokes of chain and anvil.
        .pat(
            "D",
            &["K X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x .xx. \
               | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X... ...."],
        )
        .pat(
            "E",
            &["K X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X.x. X... \
               | X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X... ...."],
        )
        // The crane twice as fast, and then the motif itself.
        .pat(
            "F",
            &["K X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X... .... \
               | X..X ..X. X..X ..X. | X..X ..X. X..X .... | X..X ..X. X..X ..X. | X..X ..X. X..X ...."],
        )
        .pat(
            "G",
            &["K X... .... X.x. .... | X... .... X.x. ...x | X... .... X.x. .... | X..x .... X... .... \
               | X... .... X.x. .... | X... .... X.x. ...x | X... .... X.x. .... | X... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -1.0), (64, -1.5), (112, -2.5)]);
    s.kit("Kick Press", &[(K, press())])
        .mix(-0.5, 0.0, 0.0, 0.0)
        .pat(
            "A",
            &["K .... X... .... X... | .... X... .... X... | .... X... .... X... | .... X... .... X... \
               | .... X... .... X... | .... X... .... X... | .... X... .... X... | .... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -1.5)])
        .pat(
            "B",
            &["K .... X... .... X... | .... X... .... X... | .... X... .... X... | .... X... .... X... \
               | .... X... .... X... | .... X... .... X... | .... X... .... X... | .... X... .... ...."],
        )
        .pat(
            "C",
            &["K .... X... .... X... | .... X... .... X... | .... X... .... X... | .... X... .... .... \
               | .... X... .... X... | .... X... .... X... | .... X... .... X... | .... X... .... X..."],
        )
        .auto(chan(strip::VOLUME), &[(0, -1.0)]);

    // The iron --------------------------------------------------------------------------------------------------------

    // It falls together with the press, so it brings body instead of one more peak.
    let whip = drummer::whip().drive(Shape::Tanh, 3.0).peak_to(-1.0);
    s.play("Whip", whip).bus(Drums).mix(-2.0, 0.0, 0.0, 0.0).room(-14.0).cave(-19.0).pat(
        "A",
        &[". . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
           | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
           | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
           | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . . . . ."],
    );
    // With four kicks to the bar the press loses its own blow, and hands join it.
    let two = press().high_pass(140.0).peak_to(0.0).add(&drummer::claps(), 0.0, -5.0).peak_to(0.0);
    s.play("Press", two.drive(Shape::Tanh, 3.0).peak_to(-1.0)).bus(Drums).mix(-2.0, 0.0, 0.0, 0.0).room(-14.0).pat(
        "A",
        &[". . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
           | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
           | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
           | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . . . . ."],
    );
    // The cook with his chain and his pans, and the two anvils. Four bars to a line; in the marches and in the last
    // drop the second half of a section has a line of its own.
    let iron: [(&[&str], &[&str]); 8] = [
        // The shift, and the march: the light anvil has the seventh sixteenth, the heavy one the last eighth.
        (
            &[
                "K ...X .... ...X .... | ...X .... ...X ...o | ...X .... ...X .... | ...X .... ...X x.x2",
                "D g..o ..g. .g.o ..g. | ..g. .g.g ..o. .g.. | g..o ..g. .g.o ..g. | ..g. .g.g .o.g ....",
            ],
            &[
                "L .... ..X. .... .... | .... ..X. .... .... | .... ..X. .... .... | .... ..X. .... .o..",
                "H .... .... .... ..X. | .... .... ..o. ..X. | .... .... .... ..X. | .... .... .o.. ..x.",
            ],
        ),
        // Four bars later the chain drags, and the light one has an echo.
        (
            &[
                "K ..xX .... ..oX .... | ..xX .... ..oX ...o | ..xX .... ..oX .... | ..xX .... ..oX x.x2",
                "D g..g .g.. g..o ..g. | g..g .g.. .g.o ..g. | g..g .g.. g..o ..g. | g..g .g.. .... ....",
            ],
            &[
                "L .... ..Xo .... .... | .... ..X. .... .... | .... ..Xo .... .... | .... ..X. .... ....",
                "H .... .... .... ..X. | .... .... .... ..Xo | .... .... .... ..X. | .... .... .... ..X.",
            ],
        ),
        // The march climbs: pots in the second bar of every two.
        (
            &[
                "K ..xX ..o. ..xX ..o. | ..xX ..o. ..xX .xo. | ..xX ..o. ..xX ..o. | ..xX ..o. ..2X x...",
                "P .... .... .... .... | .... .... .x.x .... | .... .... .... .... | .... .... x.x. x...",
                "D g..o .g.. .g.o .g.. | g..o .g.. .... .g.. | g..o .g.. .g.o .g.. | g..o .g.. .... ....",
            ],
            &[
                "L .... ..X. .... .... | .... ..X. .... .... | .... ..X. .... .... | .... ..X. .... ....",
                "H .... .... .... ..X. | .... .... .... ..X. | .... .... .... ..X. | .... .... .... ..X.",
            ],
        ),
        // Then in every bar.
        (
            &[
                "K ..xX ..o. ..xX ..o. | ..2X ..o. ..xX .xo. | ..xX ..o. ..xX ..o. | ..2X ..o. .... ....",
                "P .... .... .x.x .... | .... .... .x.x ..o. | .... .... .x.x .... | .... .... .... ....",
                "D g..o .g.. .... .g.. | g..o .g.. .... .g.. | g..o .g.. .... .g.. | g..o .g.. .... ....",
            ],
            &[
                "L .... ..X. .... .... | .... ..Xo .... .... | .... ..X. .... .... | .... ..X. .... ....",
                "H .... .... .... ..X. | .... .... .... ..X. | .... .... .... ..Xo | .... .... .... ....",
            ],
        ),
        // The crane: the chain runs over its wheel, a knife opens every second bar, one anvil begins the blows and the
        // other ends them.
        (
            &[
                "K x.o. x.o. x.o. x.o. | x.o. x.o. x.o. xxo. | x.o. x.o. x.o. x.o. | x.o. x.o. x.o. x2x2",
                "C X... .... .... .... | .... .... .... .... | X... .... .... .... | .... .... .... ....",
                "D .g.. .g.g .g.. .g.g | .g.. .g.g .g.. .g.g | .g.. .g.g .g.. .g.g | .g.. .g.g .g.. ....",
            ],
            &[
                "L ...X .... ...X .... | ...X .... ...X .... | ...X .... ...X .... | ...X .... ...X ....",
                "H .... .... .... ..X. | .... .... .... ..X. | .... .... .... ..X. | .... .... .... ..X.",
            ],
        ),
        // With all its weight: both on every blow.
        (
            &[
                "K x.o. x.o. x.o. xoo. | x.o. x.o. x.o. xxo. | x.o. x.o. x.o. xoo. | x.o. x.o. x.o. x2x2",
                "C X... .... .... .... | X... .... .... .... | X... .... .... .... | X... .... .... ....",
                "D .g.. .g.g .g.. .g.g | .g.. .g.g .g.. .g.g | .g.. .g.g .g.. .g.g | .g.. .g.g .g.. ....",
            ],
            &[
                "L ...X ..x. ...X ..x. | ...X ..x. ...X ..x. | ...X ..x. ...X ..x. | ...X ..x. ...X ..x.",
                "H .... ..X. .... ..X. | .... ..X. .... ..X. | .... ..X. .... ..X. | .... ..X. .... ..X.",
            ],
        ),
        // The last drop, where the guitar has the middle: only the chain between the kicks, and the anvils.
        (
            &["K ..o. ..o. ..o. ..o. | ..o. ..o. ..o. .oo. | ..o. ..o. ..o. ..o. | ..o. ..o. ..o. o2o2"],
            &[
                "L .... ..X. .... .... | .... ..X. .... .... | .... ..X. .... .... | .... ..X. .... ....",
                "H .... .... .... ..X. | .... .... .... ..X. | .... .... .... ..X. | .... .... ..x. ..X.",
            ],
        ),
        // And the pots with the rhythm of the motif.
        (
            &[
                "K ..o. ..o. ..o. ..o. | ..o. ..o. ..o. .oo. | ..o. ..o. ..o. ..o. | ..o. ..o. .... ....",
                "P x..o ..o. x..o ..x. | x..o ..o. x..o .xx. | x..o ..o. x..o ..x. | x..o ..o. .... ....",
            ],
            &[
                "L .... ..X. .... .... | .... ..Xo .... .... | .... ..X. .... .... | .... ..X. .... ....",
                "H .... .... .... ..X. | .... .... .... ..X. | .... .... .... ..X. | .... .... .... ....",
            ],
        ),
    ];
    let iron = record(8, |i| {
        let (cook, smith) = iron[i];
        let s = kitchen::hands(cook, BPM, HANDS, 1 + i as u64).add(&anvils(smith, 0.0, 51 + i as u64), 0.0, -4.0);
        let s = damped(drummer::worn(s, 0.3));
        s.eq(320.0, 0.7, 3.0).eq(4500.0, 0.7, -5.0).highs(7000.0, -2.0).width(1.3).peak_to(-1.0)
    });
    needle(s.play("Iron", iron.clone()))
        .bus(Drums)
        .mix(2.0, 0.0, 0.0, 0.0)
        .room(-18.0)
        .pat("A", &["0:64 0:48 .:16"])
        .pat("B", &["0:64 4:56 .:8"])
        .pat("C", &["8:64 12:56 .:8"])
        .pat("D", &["16:64 16:56 .:8"])
        .pat("E", &["20:64 20:56 .:8"])
        .pat("F", &["24:64 28:56 .:8"])
        // The first time the motif stands alone.
        .pat("G", &["20:56 .:8 | .:32 4:28 .:4"])
        .pat("H", &["0:64 0:56 .:8"]);
    // Small things in place of hats: steam, a knife on the steel, the timer. In the marches and at the crane the valve
    // opens where no iron falls, before the blows.
    let valves: [&[&str]; 4] = [
        &[
            "S .... ..x. .... ..x. | .... ..x. .... ..X. | .... ..x. .... ..x. | .... ..x. .... ..X.",
            "W ..x. ...o ..x. ...o | ..x. ...o ..x. .o.. | ..x. ...o ..x. ...o | ..x. ...o ..x. .oo.",
            "T x.o. x.o. x.o. x.o. | x.o. x.o. x.o. x.o. | x.o. x.o. x.o. x.o. | x.o. x.o. x.o. x.o.",
        ],
        &["S ..x. .... ..X. .... | ..x. .... ..X. .o.. | ..x. .... ..X. .... | ..x. .... ..X. .x.."],
        &[
            "S ..x. .... ..X. .... | ..x. .... ..X. .o.. | ..x. .... ..X. .... | ..x. .... ..X. X.X.",
            "W x..o x..o x..o x..o | x..o x..o x..o xo.o | x..o x..o x..o x..o | x..o x..o xo.o ....",
        ],
        &[
            "S ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. .X.X",
            "W x..o ..x. x..o ..x. | x..o ..x. x..o .ox. | x..o ..x. x..o ..x. | x..o ..x. x.o. x...",
        ],
    ];
    let valves = record(4, |i| {
        let s = kitchen::hands(valves[i], BPM, HANDS, 5 + i as u64).peak_to(0.0).drive(Shape::Tanh, 5.0);
        damped(s.high_pass(300.0)).width(1.6).peak_to(-1.0)
    });
    // It joins four bars late; only the second march and the second crane have it from their first bar. The last shift
    // loses it halfway.
    needle(s.play("Valves", valves.clone()))
        .bus(Drums)
        .mix(-5.0, 0.0, 0.0, 0.0)
        .room(-16.0)
        .pat("A", &[".:64 0:48 .:16"])
        .auto(chan(strip::VOLUME), &[(0, -7.0)])
        .pat("B", &[".:64 8:56 .:8"])
        .pat("C", &["8:64 16:56 .:8"])
        .pat("D", &["8:64 8:56 .:8"])
        .pat("E", &[".:64 24:56 .:8"])
        .pat("F", &["0:64 .:64"])
        .auto(chan(strip::VOLUME), &[(0, -7.0)]);
    // Real hats at three forces. They need a push into the tape, or only their first millisecond is loud.
    let hats: [&[&str]; 4] = [
        &["H x..o x.g. x..o x.go | x..o x.g. x..o xg.o | x..o x.g. x..o x.go | x..o x.g. xg.o x.oo"],
        &[
            "H x.og X.og x.og X.og | x.og X.og x.og X.o. | x.og X.og x.og X.og | x.og X.og xoog X.oo",
            "O .... .... .... .... | .... .... .... ...x | .... .... .... .... | .... .... .... ....",
        ],
        &[
            "R X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.x. | X.o. x.o. X.o. x.o. | X.o. x.o. X.x. X.x.",
            "H ..og ..og ..og ..og | ..og ..og ..og .oog | ..og ..og ..og ..og | ..og ..og .oog oooo",
        ],
        &[
            "O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ....",
            "H x..g x..g x..g x..g | x..g x..g x..g x.og | x..g x..g x..g x..g | x..g x..g x... x.oo",
        ],
    ];
    let hats = record(4, |i| {
        let s = drummer::play(hats[i], BPM, HANDS, 0.0, 5 + i as u64).high_pass(500.0).peak_to(0.0);
        damped(s.drive(Shape::Tanh, 4.0).high_pass(700.0)).width(1.4).peak_to(-1.0)
    });
    needle(s.play("Hats", hats))
        .bus(Drums)
        .mix(2.0, 0.0, 0.0, 0.0)
        .room(-16.0)
        .pat("B", &["0:64 0:56 .:8"])
        .pat("C", &["8:64 8:56 .:8"])
        .pat("D", &["16:64 16:56 .:8"])
        // The ride of the crane is there to be heard.
        .auto(chan(strip::VOLUME), &[(0, 4.0)])
        .pat("E", &["24:64 24:56 .:8"])
        .pat("F", &["24:56 .:8 | .:32 24:28 .:4"]);
    // The winch, when the crane lifts for the second time: its pawl clicks faster and faster, and then it slips.
    let pawl = kitchen::hands(
        &["R o.gX .gXg o.gX .gXg | o.gX .gXg o.gX ogXg | oogX ogXg oogX ogXg | oogX ogXg oogX o2Xo \
           | xogX ooXo xogX ooXo | xogX ooXo xogX o2X2 | x2oX o2Xo x2oX o2X2 | x2oX o2X2 4444 ...."],
        BPM,
        HANDS,
        17,
    );
    let pawl = pawl.peak_to(0.0).drive(Shape::Tanh, 14.0).high_pass(500.0).width(1.3).peak_to(-1.0);
    needle(s.play("Winch", pawl)).bus(Drums).mix(-2.0, 0.0, 0.0, 0.0).room(-14.0).pat("A", &["0:128"]);
    s.play("Smiths", smiths()).bus(Drums).mix(1.0, 0.0, 0.0, 0.0).room(-14.0).cave(-15.0).pat("A", &["C4:128"]);
    // A drummer on a worn record: toms for the smiths, and a whole kit beside the last drop.
    let beside: [&[&str]; 2] = [
        &[
            "L X... ..x. .... ..x. | X... ..x. ...o ..x. | X... ..x. .... ..x. | X... .... .... ....",
            "T .... .... ..x. .... | .... .... ..x. x... | .... .... ..x. .... | .... .... .... ....",
            "K o... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ....",
        ],
        &[
            "K x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x..x ....",
            "S .... X..g .g.g X..o | ..g. X..g .g.g X.g. | .... X..g .g.g X..o | ..g. X..g .g.o X.oo",
            "H X.og x.og X.og x.og | X.og x.og X.og x.g. | X.og x.og X.og x.og | X.og x.og X.og x...",
            "R X... x... x... x... | X... x... x... x... | X... x... x... x... | X... x... x... x...",
        ],
    ];
    let beside = record(2, |i| {
        let s = drummer::play(beside[i], BPM, HANDS, [-2.0, 0.0][i], [21, 9][i]);
        drummer::worn(s, 0.35).high_pass(110.0).peak_to(-1.0)
    });
    needle(s.play("Drummer", beside))
        .bus(Drums)
        .mix(4.0, 0.0, 0.0, 0.0)
        .room(-15.0)
        .pat("A", &["0:64 0:64"])
        .pat("B", &["16:64 16:56 .:8"])
        .pat("C", &["16:56 .:8 | .:32 20:28 .:4"]);
    // Eight fills by hand, half a bar each, none of them twice.
    let fills = [
        // Bar 16: two toms and two anvils.
        vec![
            (0.0, 'S', -2.0),
            (1.05, 'S', -13.0),
            (2.0, 'T', -3.0),
            (3.06, 'T', -8.0),
            (4.0, 'b', -2.0),
            (4.02, 'L', -3.0),
            (5.08, 'L', -7.0),
            (6.0, 'a', -3.0),
            (6.05, 'F', -1.0),
        ],
        // Bar 24: down the stairs, and a door falls shut behind him.
        vec![
            (0.0, 'S', -1.0),
            (1.97, 'T', -2.0),
            (2.96, 'T', -7.0),
            (3.55, 'L', -4.0),
            (4.04, 'L', -1.5),
            (6.0, 'd', 0.0),
            (6.0, 'F', -3.0),
        ],
        // Bar 28: the smiths have come back to the one, and he fills their break.
        vec![
            (0.0, 'L', -2.0),
            (1.0, 'L', -9.0),
            (2.02, 'T', -3.0),
            (2.97, 'L', -6.0),
            (4.0, 'F', 0.0),
            (5.5, 'T', -5.0),
            (6.03, 'L', -2.0),
            (7.04, 'F', -1.0),
        ],
        // Bar 40: a chain runs out.
        vec![
            (0.0, 'k', 0.0),
            (0.0, 'S', -3.0),
            (2.0, 'L', -3.0),
            (3.0, 'L', -8.0),
            (4.0, 'T', -1.0),
            (4.97, 'T', -8.0),
            (6.0, 'c', 0.0),
            (6.02, 'L', -3.0),
            (7.0, 'F', -1.0),
        ],
        // Bar 72: a flam and a long step down.
        vec![
            (0.0, 'S', -1.0),
            (1.7, 'S', -12.0),
            (1.95, 'S', -3.0),
            (3.0, 'T', -5.0),
            (4.0, 'b', -1.0),
            (4.02, 'F', -1.0),
            (7.0, 'L', -2.0),
        ],
        // Bar 80: a gallop.
        vec![
            (0.0, 'L', -1.0),
            (0.97, 'L', -9.0),
            (2.0, 'L', -3.0),
            (3.0, 'T', -1.0),
            (4.03, 'T', -8.0),
            (5.0, 'L', -3.0),
            (6.0, 'F', 0.0),
            (6.95, 'a', -3.0),
        ],
        // Bar 92: somebody sweeps the forks off the table.
        vec![(0.0, 'T', -5.0), (3.0, 'c', -1.0), (4.0, 'f', 2.0), (6.05, 'L', -4.0)],
        // Bar 96: both hands, into the gong.
        vec![
            (0.0, 'F', -3.0),
            (1.02, 'L', -8.0),
            (2.0, 'L', -3.0),
            (3.0, 'T', -4.0),
            (3.96, 'S', -3.0),
            (4.03, 'b', -3.0),
            (5.0, 'T', -6.0),
            (5.96, 'F', 0.0),
        ],
    ];
    needle(s.play("Fills", record(8, |i| fill(&fills[i], 31 + i as u64))))
        .bus(Drums)
        .mix(1.0, 0.0, 0.0, 0.0)
        .room(-11.0)
        .cave(-19.0)
        .pat("B", &[".:120 0:8"])
        .pat("C", &[".:120 4:8"])
        .pat("D", &[".:56 8:8 .:64"])
        .pat("E", &[".:120 12:8"])
        .pat("F", &[".:120 16:8"])
        .pat("G", &[".:120 20:8"])
        .pat("H", &[".:56 24:8 .:56 28:8"]);

    // The bass --------------------------------------------------------------------------------------------------------

    // Strict sixteenths. The note that moves comes with the chain and with the anvil; the first time it is short, so
    // that there is a breath before the snare. Each bar ends with an octave, without an accent: the snare stays on top.
    let stride = |up: &str, turn: &str| {
        format!(
            "G2! G2v50' G2v72' {up}!' {up}v55' {up}v72' {up}!' {up}v60' \
             G2! G2v50' {turn}!' {turn}v60' G2! G2v55' G3v84' G2v60'"
        )
    };
    let sink = [stride("Db3n", "Ab2"), stride("C3", "Ab2"), stride("Bb2", "Ab2")].join(" | ");
    let climb = [stride("Bb2", "Ab2"), stride("C3", "Ab2"), stride("Db3n", "Bb2")].join(" | ");
    let home = "G2! G2v50' G2v72' Ab2! Ab2v55' Ab2v72' Ab2!' Ab2v60' G2! G2v50' F2!' F2v60'";
    let turn = "G2! G2v50' G2v72' D3! D3v55' D3v72' D3!' D3v60' \
                Eb3!' Eb3v60' D3!' D3v60' Db3n!' Db3nv60' C3!' C3v60'";
    // The crane: half a bar on one root, the octave on the strokes between the boots.
    let half = |root: &str| {
        let (low, high) = root.split_once('/').expect("a root and its octave");
        format!("{low}! {low}v45' {low}v62' {high}!' {low}v45' {low}v62' {high}!' {low}v50'")
    };
    let lift = |roots: &[&str]| roots.iter().map(|r| [half(r), half(r)].join(" ")).collect::<Vec<_>>().join(" | ");
    let up = lift(&["G2/G3", "Ab2/Ab3", "Bb2/Bb3", "C3/C4", "Db3n/Db4n", "C3/C4", "Bb2/Bb3", "Ab2/Ab3"]);
    let higher = lift(&["G2/G3", "Ab2/Ab3", "Bb2/Bb3", "C3/C4", "Db3n/Db4n", "D3/D4", "Eb3/Eb4"]);
    // And at double speed, two roots to the bar.
    let fast = [["G2/G3", "Ab2/Ab3"], ["Bb2/Bb3", "C3/C4"], ["Db3n/Db4n", "C3/C4"], ["Bb2/Bb3", "Ab2/Ab3"]];
    let fast = fast.map(|bar| bar.map(half).join(" ")).join(" | ");
    // Against four kicks it pushes on the eighths between them.
    let push = |up: &str, high: &str, turn: &str| {
        format!(
            "G2v80' G2v55' G3v84' {up}!' {up}v75' {up}v55' {high}! {up}v75' \
             G2v80' G2v55' {turn}! {turn}v75' G2v80' G2v55' G3v84' G2v75'"
        )
    };
    let below =
        [push("Db3n", "Db4n", "Ab2"), push("C3", "C4", "Ab2"), push("Bb2", "Bb3", "Ab2"), push("Ab2", "Ab3", "F2")]
            .join(" | ");
    // The motif: first only its blows, with nothing on the two and the four but the snare, then it runs.
    let bare = "G2!:2 . G2!' . . Bb2!:2 Ab2!:2 . G2!' . . Db3n!:2 | D3!:2 . Db3n!' . . Bb2!:2 Ab2!:2 . G2!:2 .:3";
    let runs = "G2! G2v50' G2v70' G2! G2v50' G2v70' Bb2!' Bb2v60' \
                Ab2! Ab2v50' Ab2v70' G2! G2v50' G2v70' Db3n!' Db3nv60' \
                | D3! D3v50' D3v70' Db3n! Db3nv50' Db3nv70' Bb2!' Bb2v60' Ab2! Ab2v50' Ab2v70' G2! .:4";
    let boots = "G2! .:7 G2!' . G2v80' . .:4";
    bass::ebm(&mut s, "EBM")
        .mix(-2.5, 0.0, 0.0, 0.0)
        .eq(1.0, 0.0, 0.0)
        .duck("Whip", -30.0, 4.0, 0.08)
        // Behind a door that opens.
        .pat("A", &[&format!(".:16 | .:16 | .:16 | .:16 | {sink} | G2! . . . .:12")])
        .auto(inst(synth::CUTOFF), &[(0, 130.0), (64, 130.0), (96, 260.0), (112, 700.0)])
        .auto(chan(strip::VOLUME), &[(0, -6.0), (64, -6.0), (112, -2.0)])
        .pat("B", &[&format!("{sink} | {home} G2! . G3!' . | {sink} | {home} .:4")])
        .lock(
            inst(synth::CUTOFF),
            280.0,
            1300.0,
            "4126 3264 4153 4163 | 4126 3264 4153 4163 | 4126 3264 4153 4175 | 4126 3264 4153 4.7. \
             | 4127 4275 5264 5274 | 4127 4275 5264 5274 | 5236 7365 6375 6385 | 5236 7365 6374 ....",
        )
        .pat("C", &[&format!("{climb} | {turn} | {climb} | D3! D3v55' D3v62' D3! D3v55' D3v62' Db3n! C3! .:8")])
        .lock(
            inst(synth::CUTOFF),
            300.0,
            1600.0,
            "4126 3264 4153 4163 | 4126 3264 4153 4163 | 4127 4275 5264 5274 | 5237 5385 7474 7474 \
             | 4126 3264 4153 4163 | 4127 4275 5264 5274 | 5236 7365 6375 6385 | 8485 8474 .... ....",
        )
        .pat("D", &[&up])
        .lock(
            inst(synth::CUTOFF),
            260.0,
            1500.0,
            "4126 1262 4126 1262 | 4126 1262 4126 1262 | 4127 1272 4127 1272 | 4127 1272 4127 1272 \
             | 5237 2372 5237 2372 | 5237 2372 5237 2372 | 4127 1272 4127 1272 | 4126 1262 4126 1262",
        )
        .pat("E", &[&format!("{higher} | {} .:8", half("F3/F4"))])
        .lock(
            inst(synth::CUTOFF),
            280.0,
            2000.0,
            "4126 1262 4126 1262 | 4126 1262 4126 1262 | 4127 1272 4127 1272 | 4127 1272 4127 1272 \
             | 5237 2372 5237 2372 | 5237 2372 5237 2372 | 5238 2382 5238 2382 | 6349 3493 .... ....",
        )
        .pat("F", &[&format!("{below} | {below}")])
        .lock(
            inst(synth::CUTOFF),
            300.0,
            1500.0,
            "3156 3173 3163 3163 | 3156 3173 3163 3163 | 3156 3173 3163 3163 | 3156 3173 3173 3183 \
             | 3156 3173 3163 3163 | 3156 3173 3163 3174 | 3167 3184 3174 3174 | 4178 4195 4185 4185",
        )
        .auto(chan(strip::VOLUME), &[(0, -4.0)])
        .pat("G", &[&format!("{fast} | {bare} | {runs}")])
        .lock(
            inst(synth::CUTOFF),
            320.0,
            2000.0,
            "4126 1262 4126 1262 | 4127 1272 4127 1272 | 5237 2372 5237 2372 | 4127 1272 4127 1272 \
             | 7..7 ..7. 7..7 ..8. | 8..8 ..7. 7..7 .... | 8238 2384 8238 2384 | 8238 2384 8238 ....",
        )
        // At the end of the shift the door closes again.
        .pat("H", &[&format!("{sink} | {home} G2! . . . | {boots} | {boots} | .:16 | .:16")])
        .auto(inst(synth::CUTOFF), &[(0, 700.0), (32, 520.0), (64, 260.0), (96, 160.0)]);
    // The chainsaw asks with the first half of the hook, and at the end it plays the motif with everybody.
    voice::saw_riff(&mut s, "Saw riff")
        .mix(-1.0, 0.0, 0.0, 0.0)
        .set(inst(sampler::CUTOFF), 2200.0)
        .set(inst(sampler::RESONANCE), 0.25)
        // The bass below it has the lows.
        .fx(Filter, &[("type", 2.0), ("cutoff", 160.0), ("resonance", 0.0)])
        .duck("Whip", -30.0, 4.0, 0.08)
        .pat(
            "A",
            &["G1!:3 Db2n!:3 Db2n:2 G1!:2 Ab1!:2 G1!:3 . | G1!:3 C2!:3 C2:2 G1!:2 Ab1!:2 G1!:3 . | .:16 | .:16 \
               | G1!:3 Db2n!:3 Db2n:2 G1!:2 Ab1!:2 G1!:3 . | G1!:3 C2!:3 C2:2 G1!:2 Ab1!:2 G1!:3 . \
               | G1!:3 Bb1!:3 Bb1:2 G1!:2 Ab1!:2 G1!:3 . | G1!:3 Ab1!:3 Ab1:2 G1!:2 .:6"],
        )
        .pat(
            "B",
            &["G1!:2 . G1 . . G1!:2 Ab1!:2 . Ab1 . . Ab1!:2 | Bb1!:2 . Bb1 . . Bb1!:2 C2!:2 . C2 . . C2!:2 \
               | Db2n!:2 . Db2n . . Db2n!:2 C2!:2 . C2 . . C2!:2 | Bb1!:2 . Bb1 . . Bb1!:2 Ab1!:3 .:5 \
               | G1!:2 . G1! . . Bb1!:2 Ab1!:2 . G1! . . Db2n!:2 | D2!:2 . Db2n! . . Bb1!:2 Ab1!:2 . G1!:2 .:3 \
               | G1!:2 . G1! . . Bb1!:2 Ab1!:2 . G1! . . Db2n!:2 | D2!:2 . Db2n! . . Bb1!:2 Ab1!:2 . G1!:2 .:3"],
        );

    // The robot. It speaks twice --------------------------------------------------------------------------------------

    // The first half of bar 8 belongs to it alone, and in the second a blade is drawn.
    s.play("Robot, sharp", voice::say("stay_sharp", &[43.0, 50.0, 55.0]))
        .bus(Voice)
        .mix(4.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:113 C4:15"]);
    // The march has halted, and it has looked at the result.
    s.play("Robot, raw", voice::say("raw", &[43.0, 50.0, 55.0]))
        .bus(Voice)
        .mix(5.5, 0.0, 0.0, 0.0)
        .pat("A", &[".:117 C4:11"]);

    // Music -----------------------------------------------------------------------------------------------------------

    // The hook on the largest lid, 55 is G3: one bar of it, with the note that moves and the note of the turn.
    let hook = |(up, turn): (u8, u8)| format!("55:3! {up}:3! {up}:2 55:2 {turn}:2! 55:4!");
    let sinks = [(61, 56), (60, 56), (58, 56), (56, 53)].map(hook).join(" | ");
    let climbs = [(58, 56), (60, 56), (61, 58)].map(hook).join(" | ");
    // What they hum on the way back out of the dark: it climbs for three bars and sinks for four.
    let hummed = format!("{climbs} | {sinks}");
    let motif = "55:3! 55:3! 58:2! 56:3! 55:3! 61:2! | 62:3! 61:3! 58:2! 56:3! 55:5!";
    let lines = [
        format!(
            "{sinks} | {} | 55:3! 60:3! 60:2 55:2 56:2! 55:2! 56:2 | 55:3! 58:3! 58:2 56:2 55:2! 53:4! \
             | 55:3! 56:3! 56:2 55:4! .:4",
            hook((61, 56))
        ),
        // It climbs, and runs back on the eighths.
        format!("{climbs} | 55:3! 62:3! 62:2 63:2! 62:2 61:2! 60:2 | {climbs} | 62:3! 62:3 61:1! 60:1 .:8"),
        // The motif, for everybody. While the crane runs twice as fast they are silent.
        format!(".:64 | {motif} | {motif}"),
        // Alone, at the end of the shift.
        format!("{sinks} | {} | {} | 55:3! 58:3! 58:2 .:8 | 56:4! .:12", hook((61, 56)), hook((60, 56))),
    ];
    let struck = |i: usize| {
        let s = pans(&lines[i], 3 + i as u64);
        // The blows of the motif stand alone, so a hand chokes them.
        if i == 2 { damped(s) } else { s }
    };
    needle(s.play("Pans", record(4, struck)))
        .bus(Synth)
        .mix(1.0, 0.0, 0.0, 0.0)
        .room(-10.0)
        .cave(-18.0)
        .duck("Whip", -30.0, 3.0, 0.08)
        .pat("A", &["0:128"])
        .pat("B", &["8:128"])
        .pat("C", &["16:128"])
        .auto(chan(strip::VOLUME), &[(0, -2.0)])
        .pat("D", &["24:128"]);
    // Half a guitar. First the hook alone, with its rests; four bars later the low string runs between its notes.
    let alone = |up: &str| format!("G3!:2 . {up}!~:2 . {up}!:2 G3!:2 Ab3!:2 G3!:2 .:2");
    let hook_on = |up: &str| format!("G3!:2 G2' {up}!~:2 G2' {up}!:2 G3!:2 Ab3!:2 G3!:2 G2' G2'");
    let (db, bb) = (hook_on("Db4"), hook_on("Bb3"));
    let low = "G3!:2 G2' Ab3!~:2 G2' Ab3!:2 G3!:2 F3!:2 G3!~_:4";
    let one = format!(
        "{} | {} | {} | G3!:2 . Ab3!~:2 . Ab3!:2 G3!:2 F3!:2 G3!~_:4 \
         | {db} | G3!:2 G2' C4!~:2 G2' C4!:2 G3!:2 Ab3!:2 Bb3!:2 G2' G2' \
         | G3!:2 G2' Bb3!~:2 G2' Bb3!:2 Ab3!:2 Bb3!:2 C4!:2 G2' G2' | Db4!:3 C4!:3 Bb3!:2 G3!~_:5 .:3",
        alone("Db4"),
        alone("C4"),
        alone("Bb3")
    );
    // Here the chainsaw has the first two bars of every four.
    let two = format!(
        ".:16 | .:16 | {bb} | {low} | .:16 | .:16 | G3!:2 G2' Bb3!~:2 G2' Bb3!:2 G3!:2 Ab3!:2 Bb3!:2 G2' G2' \
         | G3!:2 G2' Ab3!~:2 G2' Ab3!:2 G3!~_:5 .:3"
    );
    // It joins the crane on its way down, then come the blows of the motif, and then the low string runs again.
    let three = ".:16 | .:16 | Db4!~:2 . Db4 . . Db4!:2 C4!~:2 . C4 . . C4!:2 | Bb3!~:2 . Bb3 . . Bb3!:2 Ab3!~_:3 .:5 \
                 | G3!:2 . G3! . . Bb3!~:2 Ab3!:2 . G3! . . Db4!~:2 | D4!~:2 . Db4! . . Bb3!~:2 Ab3!:2 . G3!~_:3 .:2 \
                 | G3!:2 G2' G3! . G2' Bb3!~:2 Ab3!:2 G2' G3! . G2' Db4!~:2 \
                 | D4!~:2 G2' Db4! . G2' Bb3!~:2 Ab3!:2 G2' G3!~_:3 .:2";
    // While the march comes nearer, the low string alone.
    let nearer = ".:64 | G2'! . . . .:12 | G2'! . . . .:8 G2'! . G2' . \
                  | G2'! . . G2' . . G2' . G2'! . . G2' . . G2' . | G2'! .:15";
    let lead = [&one, &two, three, nearer];
    needle(s.play("Lead", record(4, |i| riff::lead(lead[i], BPM, SWING, 1.25))))
        .bus(Synth)
        .mix(0.0, 0.0, 0.0, 0.0)
        .room(-17.0)
        .duck("Whip", -30.0, 4.0, 0.08)
        .pat("A", &["0:128"])
        .pat("B", &["8:128"])
        .pat("C", &["16:128"])
        .pat("D", &["24:128"])
        .auto(chan(strip::VOLUME), &[(0, 5.0)]);
    // Blows on steel for the crane, always between the boots. Those before the press are over when it falls.
    let blows = |all: &[&str]| {
        let bars = all.iter().map(|n| spread(n, ".:3 *! . . *:2 .:3 *! . . *!:2"));
        bars.collect::<Vec<_>>().join(" | ")
    };
    // The second time in fifths; that of the sixth step is the tritone.
    let seven = blows(&["G2,D3", "Ab2,Eb3", "Bb2,F3", "C3,G3", "Db3n,Ab3", "D3,Ab3", "Eb3,Bb3"]);
    // In the second half of the march it carries the note that climbs.
    let climbs = ["Bb2", "C3", "Db3n"].map(|n| format!(".:3 {n}!:3 {n}!:2 .:8")).join(" | ");
    syn::stab_metal(&mut s, "Steel")
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::RELEASE), 0.1)
        .mix(-3.0, 0.0, 0.0, 0.0)
        .duck("Whip", -30.0, 3.0, 0.08)
        .pat("A", &[&blows(&["G2", "Ab2", "Bb2", "C3", "Db3n", "C3", "Bb2", "Ab2"])])
        .pat(
            "D",
            &[&format!("{climbs} | .:3 D3!:3 D3!:2 Eb3:2 D3!:2 Db3n:2 C3!:2 | {climbs} | D3!:3 D3!:3 Db3n! C3! .:8")],
        )
        .auto(chan(strip::VOLUME), &[(0, -4.0)])
        .pat("B", &[&format!("{seven} | .:3 F3,C4! . . F3,C4!:2 F3,C4!:2 .:6")])
        .pat(
            "C",
            &["G2!:2 . G2 . . G2!:2 Ab2!:2 . Ab2 . . Ab2!:2 | Bb2!:2 . Bb2 . . Bb2!:2 C3!:2 . C3 . . C3!:2 \
               | Db3n!:2 . Db3n . . Db3n!:2 C3!:2 . C3 . . C3!:2 | Bb2!:2 . Bb2 . . Bb2!:2 Ab2!:3 .:5 \
               | G2!:2 . G2! . . Bb2!:2 Ab2!:2 . G2! . . Db3n!:2 | D3!:2 . Db3n! . . Bb2!:2 Ab2!:2 . G2!:2 .:3 \
               | G2!:2 . G2! . . Bb2!:2 Ab2!:2 . G2! . . Db3n!:2 | D3!:2 . Db3n! . . Bb2!:2 Ab2!:2 . G2!:2 .:3"],
        );
    // Giants without words: they hang on to the load, and they stand around the lids when the light is out.
    syn::choir(&mut s, "Choir")
        .mix(-8.0, 0.0, 0.0, 0.0)
        .cave(-2.0)
        .pat("A", &["G2:16 Ab2:16 Bb2:16 C3:16 Db3n:16 C3:16 Bb2:16 Ab2:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 900.0), (127, 2200.0)])
        .pat("B", &["G2:16 Ab2:16 Bb2:16 C3:16 Db3n:16 D3:16 Eb3:16 F3:14 .:2"])
        .auto(inst(sampler::CUTOFF), &[(0, 1500.0), (127, 6000.0)])
        .auto(chan(strip::VOLUME), &[(0, -5.0)])
        // The motif over four bars: three beats for every note that had three sixteenths.
        .pat("C", &[".:32 G3:12 G3:12 Bb3:8 Ab3:12 G3:12 Db4n:16 .:24"])
        .auto(inst(sampler::CUTOFF), &[(0, 900.0), (90, 3500.0)])
        .auto(chan(strip::VOLUME), &[(0, -7.0)]);
    syn::bed(&mut s, "Drone", syn::drone(ROOT, 4, BPM))
        .mix(-12.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4:64"])
        .pat("B", &["C4:64 C4:48 .:16"])
        .auto(chan(strip::VOLUME), &[(0, -14.0), (64, -17.0)])
        // In the dark only its foot is left, below the lids.
        .pat("C", &["C4:64 C4:64"])
        .auto(inst(sampler::CUTOFF), &[(0, 3000.0), (24, 260.0), (100, 260.0), (127, 700.0)]);

    // Effects ---------------------------------------------------------------------------------------------------------

    // What rises stops dead.
    let dead = |n: f64, s: Sound| s.cut(0.0, beats(n)).fade_out(0.012);
    // Somebody works at the other end of the hall.
    let far = |note: f64| metal::far(anvil(note, 0.5));
    // The grinder leans on the steel in the rhythm of the blows, one root higher every bar.
    let grind = |roots: &[f64]| {
        let saw = |n: &f64| voice::saw_gate("...X -.x- ...X -.X-", BPM, *n);
        let bars: Vec<_> = roots.iter().enumerate().map(|(i, n)| (4.0 * i as f64, 0.0, saw(n))).collect();
        tape(&bars).high_pass(220.0).width(1.2).peak_to(-1.0)
    };
    // Seven bars of the march, for the way back out of the dark, and its tune.
    let walk = || {
        let (left, right) = (kick(), press());
        let boots: Vec<_> = (0..7)
            .flat_map(|bar| {
                let step = |at: f64, by: f64, s: &Sound| (4.0 * bar as f64 + at, by, s.clone());
                [
                    step(0.0, 0.0, &left),
                    step(1.0, -1.0, &right),
                    step(2.0, 0.0, &left),
                    step(2.5, -3.0, &left),
                    step(3.0, -1.0, &right),
                ]
            })
            .collect();
        let four = |s: &Sound| s.clone().cut(0.0, beats(16.0));
        let s = tape(&boots).add(&four(&iron), 0.0, -4.0).add(&four(&iron), beats(16.0), -4.0);
        s.add(&four(&valves), beats(16.0), -8.0).add(&pans(&hummed, 7), 0.0, -2.0).cut(0.0, beats(28.0))
    };
    // The motif on the two anvils, which are tuned to its first note and to its last. Where it has another note, the
    // one that goes with it.
    let clang = || {
        anvils(
            &[
                "L X..X ..X. ...X .... | X... ..X. ...X .... | X..X ..X. ...X .... | X... ..X. ...X ....",
                "H .... .... X... ..X. | ...X .... X... .... | .... .... X... ..X. | ...X .... X... ....",
            ],
            0.0,
            61,
        )
    };
    // A flame so near that one hears it burn.
    let flame = || kitchen::burner(BPM).highs(3000.0, 10.0).peak_to(0.0).drive(Shape::Tanh, 6.0).peak_to(-1.0);
    let lids = || {
        let notes = [(8.0, 55.0), (11.0, 55.0), (14.0, 58.0), (16.0, 56.0), (19.0, 55.0), (22.0, 61.0)];
        tape(&notes.map(|(at, note)| (at, 0.0, kitchen::lid(note).space(&CAVE, -4.0).peak_to(-1.0))))
    };
    let tapes = [
        ("shift", -4.0),
        ("march", -2.5),
        ("iron", 0.0),
        ("crane", -3.0),
        ("power cut", -1.0),
        ("approach", 3.0),
        ("drop two", -2.5),
        ("everybody", -3.0),
        ("last shift", -1.5),
    ];
    let sounds = at_once(tapes.len(), |i| match tapes[i].0 {
        "shift" => tape(&[
            (0.0, 0.0, gong()),
            (0.0, -9.0, kitchen::sear()),
            (5.5, -13.0, far(HEAVY)),
            // Somebody over there already knows the tune.
            (8.0, -6.0, pans(&[(61, 56), (60, 56)].map(hook).join(" | "), 9).only_space(&CAVE)),
            (21.5, -13.0, far(LIGHT)),
            (24.0, -6.0, dead(4.0, kitchen::ratchet(4.0, BPM))),
            (28.0, -3.0, kitchen::door()),
            // Free exactly on the one.
            (31.25, 3.0, kitchen::knife(BPM)),
        ]),
        // This one and that of the crane last for two sections.
        "march" => tape(&[
            (0.0, 0.0, crash()),
            (0.0, -2.0, moves::blast(ROOT, 2).high_pass(75.0)),
            (15.5, -13.0, far(HEAVY)),
            (31.0, -14.0, kitchen::steam(0.8)),
            (32.0, -4.0, kitchen::sear()),
            (47.0, -6.0, bite()),
            (47.5, -13.0, far(LIGHT)),
            (62.0, -5.0, bite()),
        ]),
        "iron" => tape(&[
            (0.0, -3.0, gong()),
            (12.0, -4.0, bite()),
            (14.0, -12.0, kitchen::steam(0.8)),
            (24.0, 0.0, dead(8.0, kitchen::ratchet(8.0, BPM))),
        ]),
        "crane" => tape(&[
            (0.0, 0.0, crash()),
            (0.0, -5.0, metal::girder(ROOT)),
            (16.0, -7.0, metal::girder(36.0)),
            (32.0, -1.0, crash()),
            (32.0, -5.0, kitchen::sear()),
            (32.0, -1.5, grind(&[43.0, 44.0, 46.0, 48.0, 49.0, 50.0, 51.0])),
            // The kettle wakes up under the last three bars.
            (49.5, -2.0, dead(14.0, kitchen::whistle(91.0, beats(14.0)))),
        ]),
        "power cut" => tape(&[
            (0.0, 0.0, metal::girder(ROOT)),
            (0.0, -1.0, kicks::boom(ROOT)),
            (0.0, -4.0, gong()),
            (0.0, 1.0, run_down()),
            (1.0, -9.0, voice::saw_die(3.2)),
            (5.0, -13.0, kitchen::steam(0.8)),
            (0.0, -3.0, lids()),
            (13.5, -14.0, far(LIGHT)),
            (21.5, -14.0, far(HEAVY)),
            (23.0, -2.0, flame()),
        ]),
        "approach" => tape(&[
            (0.0, 0.0, approach(walk())),
            // It halts: both boots at once.
            (28.0, 0.0, kitchen::hammer(1.2).add(&kick(), 0.0, -1.0).peak_to(-1.0)),
            (31.05, -9.0, fork()),
        ]),
        "drop two" => tape(&[
            (0.0, 0.0, crash()),
            (0.0, -4.0, gong()),
            (0.0, 0.0, moves::blast(ROOT, 3).high_pass(75.0)),
            (16.0, -7.0, kitchen::sear()),
            (32.0, -1.0, crash()),
            (32.0, -6.0, bite()),
            (48.0, -7.0, kitchen::sear()),
        ]),
        "everybody" => tape(&[
            (0.0, -1.0, crash()),
            (0.0, -5.0, metal::girder(ROOT)),
            (14.0, -3.0, bite()),
            // The motif stands alone, so no bronze over it; that comes when the drummer does.
            (16.0, -1.0, gong()),
            (16.0, 5.0, clang()),
            (24.0, 0.0, crash()),
            (30.75, 0.0, bite()),
        ]),
        _ => tape(&[
            (0.0, -1.0, gong()),
            (0.0, -10.0, moves::horn(ROOT, 8.0, BPM)),
            (15.5, -12.0, far(HEAVY)),
            (19.5, -12.0, far(LIGHT)),
            (23.5, -11.0, far(HEAVY)),
            (24.0, -3.0, dead(7.75, kitchen::ratchet(8.0, BPM))),
        ]),
    });
    for ((name, by), sound) in tapes.into_iter().zip(sounds) {
        s.play(&format!("Tape, {name}"), sound).bus(Effects).mix(by, 0.0, 0.0, 0.0).cave(-20.0).pat("A", &["C4:128"]);
    }

    s.desk.strip(Kick).gain = -1.0;
    // No more dirt than this: it lifts what rings between the strokes, and then the snare has nothing to hit into.
    s.desk.strip(Drums).drive = 3.5;
    s.desk.strip(Drums).glue = 1.5;
    s.desk.strip(Drums).air = 1.5;
    s.desk.strip(Bass).duck = 11.0;
    s.desk.strip(Bass).gain = 0.5;
    s.desk.strip(Synth).low_cut = 60.0;
    s.desk.strip(Synth).width = 1.4;
    s.desk.strip(Voice).low_cut = 50.0;
    s.desk.strip(Effects).glue = 0.0;
    s.desk.sum.lows = -0.5;
    // The peaks of boots and snare end here, and the limiter has next to nothing left to do.
    s.desk.sum.clip = 5.5;

    //                       boots  iron         bass  robot  music   effects
    //                       kick   whip         ebm   sharp  pans    shift        cut
    //                       |press |press       |saw  |raw   |lead   |march       |approach
    //                       ||     ||iron       ||    ||     ||steel ||iron       ||drop two
    //                       ||     |||valves    ||    ||     |||chr  |||crane     |||everybody
    //                       ||     ||||hats     ||    ||     ||||drn ||||         ||||last shift
    //                       ||     |||||winch   ||    ||     |||||   ||||         |||||
    //                       ||     ||||||smiths ||    ||     |||||   ||||         |||||
    //                       ||     |||||||drums ||    ||     |||||   ||||         |||||
    //                       ||     ||||||||fills||    ||     |||||   ||||         |||||
    s.scene("Shift", "       AA     --AA-----    A-    A-     ----A   A---         -----");
    s.scene("March", "       BB     A-BBB---B    B-    --     A----   -A--         -----");
    s.scene("March, higher", "BB    A-CCC---C    C-    --     B-D--   ----         -----");
    s.scene("Iron", "        CC     ------AAD    --    --     -----   --A-         -----");
    s.scene("Crane", "       DB     A-DBD---E    D-    --     --AA-   ---A         -----");
    s.scene("Crane, higher", "DB    A-EDDA---    E-    --     --BB-   ----         -----");
    s.scene("Power cut", "   --     ---------    --    --     ---CC   ----         A----");
    s.scene("Approach", "    --     ---------    --    -A     -D--B   ----         -A---");
    s.scene("Drop two", "    E-     AAFEE---F    F-    --     -A---   ----         --A--");
    s.scene("Drop two, saw", "E-    AAFEE--BG    FA    --     -B---   ----         -----");
    s.scene("Everybody", "   FB     A-G-F--C-    GB    --     CCC--   ----         ---A-");
    s.scene("Last shift", "  GB     --HF----H    H-    --     D----   ----         ----A");
    s.song(&[
        (Intro, "Shift", 8),
        (Drop, "March", 8),
        (Drop, "March, higher", 8),
        (Main, "Iron", 8),
        (Main, "Crane", 8),
        (Main, "Crane, higher", 8),
        (Breakdown, "Power cut", 8),
        (Build, "Approach", 8),
        (Drop, "Drop two", 8),
        (Drop, "Drop two, saw", 8),
        (Drop, "Everybody", 8),
        (Outro, "Last shift", 8),
    ]);
    s
}
