//! Renders the music of ULTRAQOOKED. See README.md.
// Tools, of which the songs that we have use a part.
#[allow(dead_code)]
mod desk;
#[allow(dead_code)]
mod dsp;
mod master;
#[allow(dead_code)]
mod notation;
#[allow(dead_code)]
mod palette;
mod report;
mod songs;
#[allow(dead_code)]
mod sound;
#[allow(dead_code)]
mod space;

use desk::Desk;
use dsp::{Frame, RATE, Sound, db};
use master::wav;
use pf_model::{EffectKind, Project};
use songs::{SONGS, Song};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
Usage: qooked-music <command> [options]

  list                 the songs
  sounds [FAMILY...]   writes the sounds of the palette into --out as WAV files, and what can be measured of each
  check [NAME...]      mistakes in the notation, length, key
  render [NAME...]     all songs, or the named ones, into --out
      --out DIR        default: out
      --bars A-B       only these bars, counted from 1, without a loop
      --tracks         also measure every track by itself (takes as long again)
      --stems          also write every group with its rooms as a WAV file, and their sum before the master
      --lufs X         loudness, default -10
      --quality Q      of the Ogg Vorbis file, default 5
      --wav            keep the WAV file as well

Writes NAME.ogg, NAME.pulsefern (opens in Pulsefern) and NAME.txt with the measurements. Needs ffmpeg.
";

/// The highest peak we allow before Vorbis, which adds about 1 dB.
const CEILING: f64 = -2.0;
/// Seconds that may ring on after the last bar.
const TAIL: f32 = 8.0;

struct Options {
    names: Vec<String>,
    out: PathBuf,
    bars: Option<(u32, u32)>,
    tracks: bool,
    stems: bool,
    wav: bool,
    lufs: f64,
    quality: f64,
}

fn options(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options {
        names: vec![],
        out: "out".into(),
        bars: None,
        tracks: false,
        stems: false,
        wav: false,
        lufs: -10.0,
        quality: 5.0,
    };
    let mut args = args.peekable();
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        let number = |v: String| v.parse::<f64>().map_err(|_| format!("`{v}` is not a number"));
        match &*a {
            "--out" => o.out = value()?.into(),
            "--bars" => {
                let v = value()?;
                let (a, b) = v.split_once('-').ok_or("--bars is like 17-24")?;
                let n = |s: &str| s.parse::<u32>().ok().filter(|n| *n > 0).ok_or(format!("`{s}` is not a bar"));
                o.bars = Some((n(a)?, n(b)?));
            }
            "--lufs" => o.lufs = number(value()?)?,
            "--quality" => o.quality = number(value()?)?,
            "--tracks" => o.tracks = true,
            "--stems" => o.stems = true,
            "--wav" => o.wav = true,
            _ if a.starts_with('-') => return Err(format!("unknown option {a}")),
            _ => o.names.push(a),
        }
    }
    Ok(o)
}

fn chosen(names: &[String]) -> Result<Vec<&'static Song>, String> {
    if names.is_empty() {
        return Ok(SONGS.iter().collect());
    }
    names.iter().map(|n| SONGS.iter().find(|s| s.id == n).ok_or(format!("no song `{n}`"))).collect()
}

/// The finished project, or what is wrong with it.
fn build(s: &Song) -> Result<(Project, Desk), String> {
    let (mut p, desk, mut wrong) = (s.make)().finish();
    p.name = s.title.into();
    wrong.extend(p.validate().err().map(|e| e.to_string()));
    if p.song.is_empty() {
        wrong.push("no song, only scenes".into());
    }
    if wrong.is_empty() { Ok((p, desk)) } else { Err(format!("{}:\n  {}", s.id, wrong.join("\n  "))) }
}

fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

fn encode(from: &Path, to: &Path, title: &str, quality: f64) -> Result<(), String> {
    let tag = |k: &str, v: &str| ["-metadata".to_string(), format!("{k}={v}")];
    let status = Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-i"])
        .arg(from)
        .args(["-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", "-c:a", "libvorbis", "-q:a"])
        .arg(quality.to_string())
        .args(tag("TITLE", title))
        .args(tag("ARTIST", "Qooked"))
        .args(tag("ALBUM", "ULTRAQOOKED"))
        .args(tag("LICENSE", "GPL-2.0-or-later"))
        .arg(to)
        .status()
        .map_err(|e| format!("ffmpeg: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("ffmpeg: {status}")) }
}

/// Writes the groups and their sum. All get the same gain, so that nothing is cut off and they still add up.
fn stems(all: &[(String, Vec<Frame>)], out: &Path, id: &str) -> Result<String, String> {
    let n = all.iter().map(|s| s.1.len()).max().unwrap_or(0);
    let mut sum = vec![[0.0f32; 2]; n];
    for (s, x) in all.iter().flat_map(|s| s.1.iter().enumerate()).map(|(i, x)| (i, *x)) {
        sum[s] = [sum[s][0] + x[0], sum[s][1] + x[1]];
    }
    let peak = |x: &[Frame]| x.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs())) as f64;
    let top = all.iter().map(|s| peak(&s.1)).fold(peak(&sum), f64::max);
    let gain = -3.0 - db(top);
    let unmastered = ("unmastered".to_string(), sum);
    for (name, x) in all.iter().chain([&unmastered]).filter(|s| peak(&s.1) > 0.0) {
        let x = Sound(x.clone()).gain(gain);
        write(&out.join(format!("{id}_{name}.wav")), &wav(&x.0, RATE))?;
    }
    Ok(format!("stems with {gain:+.2} dB against the desk\n"))
}

fn make(s: &Song, o: &Options) -> Result<String, String> {
    let (mut p, desk) = build(s)?;
    pf_project::save(&p, &o.out.join(format!("{}.pulsefern", s.id))).map_err(|e| e.to_string())?;
    // Our own limiter knows that the song is a loop, Pulsefern's does not.
    p.master.effects.retain(|e| e.kind != EffectKind::Limiter);
    let part = o.bars.map(|(a, b)| (a - 1, b.saturating_sub(a) + 1));
    let m = desk::mix(&p, &desk, part, TAIL, o.lufs, CEILING).map_err(|e| format!("{}: {e}", s.id))?;
    let mut text = format!("{} ({}), {:.1} BPM, {} tracks\n{}", s.title, s.id, p.tempo.bpm(), p.tracks.len(), m.notes);
    text += &report::limiter(&m.limited, m.gain);
    if part.is_none() {
        text += &report::song(&p, &m.sum);
        text += &report::groups(&p, &m.groups);
    }
    if o.tracks {
        text += &report::tracks(&p, &desk)?;
    }
    if o.stems {
        text += &stems(&m.stems, &o.out, s.id)?;
    }
    let name = match o.bars {
        Some((a, b)) => format!("{}_{a}-{b}", s.id),
        None => s.id.to_string(),
    };
    let file = |ext: &str| o.out.join(format!("{name}.{ext}"));
    write(&file("wav"), &wav(&m.sum, RATE))?;
    encode(&file("wav"), &file("ogg"), s.title, o.quality)?;
    if !o.wav && desk.film.is_none() {
        let _ = std::fs::remove_file(file("wav"));
    }
    write(&file("txt"), text.as_bytes())?;
    Ok(text)
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();
    let o = options(args)?;
    match &*command {
        "list" => {
            SONGS.iter().for_each(|s| println!("{:16} {}", s.id, s.title));
            Ok(())
        }
        "sounds" => {
            std::fs::create_dir_all(&o.out).map_err(|e| format!("{}: {e}", o.out.display()))?;
            println!("{:28} {:>6} {:>6} {:>6} {}  width", "sound", "sec", "peak", "LUFS", report::BANDS);
            let wanted = |family: &str| o.names.is_empty() || o.names.iter().any(|n| n == family);
            for (family, list) in palette::ALL.iter().filter(|p| wanted(p.0)) {
                for (name, make) in *list {
                    let s = make();
                    let name = format!("{family}_{name}");
                    write(&o.out.join(format!("{name}.wav")), &wav(&s.0, RATE))?;
                    println!("{name:28} {}", report::sound(&s));
                }
            }
            Ok(())
        }
        "check" => {
            // Four at a time: each computes the sounds of its song on one core.
            for group in chosen(&o.names)?.chunks(4) {
                let built: Vec<_> = std::thread::scope(|t| {
                    let runs: Vec<_> = group.iter().map(|s| t.spawn(|| build(s).map(|(p, _)| p))).collect();
                    runs.into_iter().map(|r| r.join().unwrap_or(Err("a song crashed".into()))).collect()
                });
                for (s, p) in group.iter().zip(built) {
                    let p = p?;
                    let seconds = p.song_bars() as f64 * 240.0 / p.tempo.bpm();
                    println!("{:16} {} bars, {:.0} s, {} tracks: fine", s.id, p.song_bars(), seconds, p.tracks.len());
                }
            }
            Ok(())
        }
        "render" => {
            std::fs::create_dir_all(&o.out).map_err(|e| format!("{}: {e}", o.out.display()))?;
            let all = chosen(&o.names)?;
            // Two at a time: a song of three minutes needs 4.5 GB.
            for pair in all.chunks(2) {
                let done: Vec<_> = std::thread::scope(|t| {
                    let runs: Vec<_> = pair.iter().map(|s| t.spawn(|| make(s, &o))).collect();
                    runs.into_iter().map(|r| r.join().unwrap_or(Err("a render crashed".into()))).collect()
                });
                for text in done {
                    println!("{}", text?);
                }
            }
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
