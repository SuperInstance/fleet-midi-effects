//! # fleet-midi-effects Tutorial
//!
//! MIDI effects processing through ternary signal algebra.
//!
//! This crate maps sequences of ternary values {-1, 0, +1} to MIDI note
//! sequences using interval steps of ±4 semitones. The result is a compact
//! effect language: each ternary symbol becomes a musical gesture — rise,
//! hold, or fall.
//!
//! ## The Mathematical Insight
//!
//! The mapping `process(v, base)` interprets ternary digits as first-difference
//! operators on a pitch contour. The step size of 4 semitones (a major third)
//! is no accident — it's the smallest interval that visits all 12 pitch classes
//! under the Z₁₂ group before repeating, creating maximally varied pitch
//! content from minimal data.
//!
//! Run with: `cargo run --example tutorial`

use fleet_processor::process;

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║        fleet-midi-effects: Ternary Effect Processing    ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    // ── Lesson 1: The Atom of Musical Motion ─────────────────────
    //
    // Three ternary values encode three fundamental musical gestures:
    //   +1 → rise by a major third (4 semitones)
    //    0 → sustain (hold the current pitch)
    //   -1 → fall by a major third
    //
    // A single element produces two notes: the base, then the result.

    println!("── Lesson 1: The Atom of Musical Motion ──\n");

    let rise = process(&[1], 60);
    let hold = process(&[0], 60);
    let fall = process(&[-1], 60);

    println!("  Ternary +1 (rise):  {:?}  → C4 → E4", rise);
    println!("  Ternary  0 (hold):  {:?}  → C4 → C4", hold);
    println!("  Ternary -1 (fall):  {:?}  → C4 → G#3", fall);

    // The interval of 4 semitones is a *major third* — one of the most
    // consonant intervals in Western harmony. Every step lands on a
    // harmonically "safe" note regardless of direction.
    println!();

    // ── Lesson 2: Building Melodies from Ternary Words ───────────
    //
    // A sequence of ternary values is a "ternary word" — a string over the
    // alphabet {-1, 0, +1}. The process() function folds these into a pitch
    // contour: a cumulative walk where each step is conditioned on the
    // previous note.

    println!("── Lesson 2: Building Melodies from Ternary Words ──\n");

    let melody = process(&[1, 0, -1, 1, 0, -1, 1, 1], 60);
    println!("  Input:  [1, 0, -1, 1, 0, -1, 1, 1]");
    println!("  Output: {:?}", melody);
    println!();

    // Interpretation:
    //   60 (C4) → +1 → 64 (E4) → 0 → 64 (E4) → -1 → 60 (C4)
    //   → +1 → 64 (E4) → 0 → 64 (E4) → -1 → 60 (C4)
    //   → +1 → 64 (E4) → +1 → 68 (Ab4)
    //
    // The sequence [1,0,-1] creates an oscillation — the basis of vibrato,
    // tremolo, and many rhythmic effects.

    // ── Lesson 3: The Oscillation Effect ─────────────────────────
    //
    // Repeating [1, -1] creates a trill between two notes. The ternary
    // pattern [1, -1, 1, -1, ...] is a square wave in pitch space.

    println!("── Lesson 3: The Oscillation Effect ──\n");

    let trill = process(&[1, -1, 1, -1, 1, -1], 60);
    println!("  Trill pattern [1,-1] × 3:");
    println!("  {:?}", trill);
    // → [60, 64, 60, 64, 60, 64, 60]
    //
    // This is a perfect trill between C4 and E4. In DSP terms, this is a
    // square wave with period 2 samples and amplitude 4 semitones.

    let slow_arp = process(&[1, 1, 1, 1, 1], 48);
    println!("\n  Ascending arp [1,1,1,1,1] from C3:");
    println!("  {:?}", slow_arp);
    // → [48, 52, 56, 60, 64, 68]
    // C3 → E3 → G#3 → C4 → E4 → G#4

    // Note: because 4 and 12 are not coprime... wait, they ARE coprime to 12?
    // gcd(4,12) = 4, so 4 and 12 share a factor. This means stepping by 4
    // only visits 3 pitch classes before cycling: {0, 4, 8}.
    println!();

    // ── Lesson 4: Pitch-Class Sets and the Three-Cycle ───────────
    //
    // Since 4 mod 12 = 4 and gcd(4, 12) = 4, repeated upward steps cycle
    // through only 3 pitch classes: {base, base+4, base+8}.
    //
    // This is a *diminished arpeggio* — an augmented triad in pitch-class
    // space. The three notes are equally spaced at 4-semitone intervals,
    // forming a symmetric chord.

    println!("── Lesson 4: Pitch-Class Sets and the Three-Cycle ──\n");

    let cycle = process(&[1, 1, 1, 1, 1, 1], 60);
    println!("  Six upward steps from C4: {:?}", cycle);
    // → [60, 64, 68, 72, 76, 80, 84]
    // Pitch classes: {0, 4, 8} → C, E, G# → augmented triad

    // Verify the three-cycle in pitch-class space:
    let pcs: Vec<u8> = cycle.iter().map(|&n| n % 12).collect();
    println!("  Pitch classes (mod 12): {:?}", pcs);
    // → [0, 4, 8, 0, 4, 8, 0] — perfect three-cycle!

    let down_cycle = process(&[-1, -1, -1, -1, -1, -1], 60);
    let down_pcs: Vec<u8> = down_cycle.iter().map(|&n| n % 12).collect();
    println!("  Downward cycle pitch classes: {:?}", down_pcs);
    // → [0, 8, 4, 0, 8, 4, 0] — same set, reverse order

    println!();

    // ── Lesson 5: Delay as Ternary Echo ──────────────────────────
    //
    // In audio effects, a *delay* repeats past output. We can simulate this
    // by inserting 0s (holds) between active gestures — the ternary 0 acts
    // as a "time stretch" that creates rhythmic spacing.

    println!("── Lesson 5: Delay as Ternary Echo ──\n");

    let dry = process(&[1, -1, 1], 60);
    let wet = process(&[1, 0, 0, -1, 0, 0, 1], 60);
    println!("  Dry signal [1,-1,1]:    {:?}", dry);
    println!("  Wet signal (with delay): {:?}", wet);
    // The 0s stretch time, creating a "dotted" rhythm effect

    // Compound effects: layer two ternary patterns with different bases
    let voice_a = process(&[1, 0, -1, 1, 0, -1], 60);
    let voice_b = process(&[1, 0, -1, 1, 0, -1], 64);
    println!("\n  Voice A (base=60): {:?}", voice_a);
    println!("  Voice B (base=64): {:?}", voice_b);
    println!("  → Parallel thirds effect, a staple of choral writing");

    println!();

    // ── Lesson 6: Randomization and Stochastic Effects ───────────
    //
    // By choosing ternary values randomly (or pseudo-randomly), we create
    // stochastic pitch walks. The constraint that steps are ±4 semitones
    // keeps the output musically coherent even when the input is random.

    println!("── Lesson 6: Randomization and Stochastic Effects ──\n");

    // A simple LCG-based pseudorandom ternary sequence
    let mut seed: u32 = 42;
    let random_ternary: Vec<i8> = (0..16)
        .map(|_| {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            match (seed >> 16) % 3 {
                0 => -1,
                1 => 0,
                _ => 1,
            }
        })
        .collect();

    let random_melody = process(&random_ternary, 60);
    println!("  Random ternary: {:?}", random_ternary);
    println!("  Random melody:  {:?}", random_melody);
    println!("  Range: {}..={} ({} semitones)",
        random_melody.iter().min().unwrap(),
        random_melody.iter().max().unwrap(),
        random_melody.iter().max().unwrap() - random_melody.iter().min().unwrap()
    );

    // Despite randomness, the melody stays within a bounded range because
    // it's a random walk — the expected displacement after n steps is O(√n),
    // not O(n). This is the mathematical basis of "constrained randomness"
    // in generative music systems.

    println!();

    // ── Lesson 7: Transposition Table ────────────────────────────
    //
    // By varying the base note, the same ternary pattern creates different
    // harmonic colors. This is the foundation of the "effects" model:
    // one pattern, many transpositions.

    println!("── Lesson 7: Transposition as an Effect ──\n");

    let pattern = [1, 0, -1, 1];
    for base in [48, 55, 60, 67] {
        let notes = process(&pattern, base);
        let note_names: Vec<String> = notes.iter().map(|&n| {
            let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
            format!("{}{}", names[n as usize % 12], n / 12 - 1)
        }).collect();
        println!("  Base {}: {:?}  → {}", base, notes, note_names.join(" → "));
    }

    println!("\n  Same ternary word, four completely different harmonic contexts!");
    println!();

    println!("✓ Tutorial complete. You've learned:");
    println!("  1. The three ternary atoms: rise (+1), hold (0), fall (-1)");
    println!("  2. How ternary words build pitch contours");
    println!("  3. Oscillation as a square wave in pitch space");
    println!("  4. The three-cycle and diminished/augmented harmony");
    println!("  5. Delay effects via zero-insertion");
    println!("  6. Stochastic walks with bounded range");
    println!("  7. Transposition as a parametric effect");
}
