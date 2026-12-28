# Contributing

English and Turkish are both fine. Türkçe yazabilirsin; ayrıntılı rehber: [belgeler/GELISTIRME.md](belgeler/GELISTIRME.md).

## Report a bug

[Open an issue](https://github.com/Sagxiri/chibit/issues/new/choose) with your system, the Chibit version and the steps. For security problems follow [SECURITY.md](SECURITY.md) instead.

## Change the code

1. For anything bigger than a small fix, open an issue first so we can agree on it.
2. Fork, create a branch, make one change per pull request.
3. Run the tests: `cargo test`. Build setup for Windows and Linux is in [GELISTIRME.md](belgeler/GELISTIRME.md#kurulum).
4. Add a line to `DEGISIKLIKLER.md` if users will notice the change.

Good to know:

- Text shown to users is Turkish. Code comments are short and Turkish.
- Logic shared by both systems lives in `src/*.rs`; system calls live in `src/<module>/win.rs` and `linux.rs`. The map is in [MODULLER.md](belgeler/MODULLER.md).
- The pictures in the README come from `araclar/marka.py`, `araclar/galeri.py`, `araclar/demo_kaydi.py` and `araclar/demo_gif.py`.

## Characters

Only send art you made yourself or have permission to share, and say which. Two people should not edit the same `spritesheet.png` at once; it cannot be merged.

By contributing code or documentation you agree to release it under the [MIT License](LICENSE).
