# midilog

A practice project for learning to write **`no_std` Rust for embedded systems**.

The project reads MIDI from a digital piano (Yamaha P-45) over USB and
recognizes the chords being played. It is built on a PC first and then moved
to a Raspberry Pi Pico. The core logic is written as `no_std` without heap
allocation from the start, so the same code runs on both platforms.

## Structure

```
crates/
├── midi-core/    no_std – MIDI parser and event types
├── chord/        no_std – note state and chord recognition
├── midilog-pc/   std    – reads from the piano via midir and prints chords
└── midilog-ui/   std    – egui desktop app that shows the current chord
```

Planned: `firmware/pico/` (embassy-rp). It stays outside the workspace because
it is built for a different target.

## Getting started

```sh
cargo run -p midilog-pc       # print recognized chords in the terminal
cargo run -p midilog-ui       # show the current chord in a window
cargo test --workspace        # run all tests
cargo build -p midi-core -p chord --target thumbv6m-none-eabi   # check no_std
```

## How AI is used

The project exists for *learning*, so the work is split:

- **AI (Claude)** wrote the workspace skeleton and writes the **tests**, a few
  at a time, in small steps. It also explains concepts and reviews the code.
- **I** write all of the **implementation**: the types, signatures and logic
  that make the tests pass.

It works like TDD where the AI writes the specification in the form of tests.
Commits where the AI contributed code are marked with `Co-Authored-By`.

## References

- Carl Brandt & Clinton Roemer, *Standardized Chord Symbol Notation* (1976) — reference for chord symbol notation.
