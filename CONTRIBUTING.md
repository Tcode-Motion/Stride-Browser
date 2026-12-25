# Contributing to Stride Browser

Thanks for wanting to help. Bug fixes, features, translations, and documentation improvements are all welcome. Stride Browser is licensed under the [**GNU Affero General Public License v3.0 (`AGPL-3.0-only`)**](LICENSE), and by contributing you agree that your work is licensed under the same terms.

## Before you start

For anything larger than a small fix, open an [issue](https://github.com/Tcode-Motion/Stride-Browser/issues) first so we can agree on the approach before you spend time on it.

## Making a change

1. Fork [Tcode-Motion/Stride-Browser](https://github.com/Tcode-Motion/Stride-Browser) and create a branch for your change.
2. Build and test on 64-bit Windows with the MSVC Rust toolchain:
   ```powershell
   cargo test -p stride-browser
   .\build.ps1 -Test
   ```
   All tests must pass. See [README.md](README.md#build--test) and [BUILD.md](BUILD.md) for build details and project layout.
3. Keep the change focused and match the style of the surrounding code.
4. Open a pull request describing what changed and why.

## Translations

Interface text lives in `assets/lang.txt`, one line per string as `id|en|es|zh` (Indonesian, English, Spanish, Chinese). Keep the number of `{}` placeholders the same across all four columns — unit tests check this.

## Security

Please do not open a public issue for a security problem. Use [private vulnerability reporting](https://github.com/Tcode-Motion/Stride-Browser/security/advisories/new) instead.
