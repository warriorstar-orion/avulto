# Avulto

[Avulto][] is a Python library for working in the BYOND environment. Its goal is
to provide a straightforward Python API which leverages the [SpacemanDMM][] and
other community libraries.

Its primary use cases are to easily

- read and modify map (`.dmm`) files
- read, modify, and create icon (`.dmi`) files
- inspect and walk BYOND reflection data and ASTs

[Avulto]: https://github.com/warriorstar-orion/avulto
[SpacemanDMM]: https://github.com/SpaceManiac/SpacemanDMM

## Usage

Avulto supports CPython 3.12+ and PyPy 3.12. PyPy 8.0 and 8.1 wheels target
Windows x64 and Linux (glibc) on x86-64 and ARM64.

Avulto is available as a [release][] on PyPI. See [DEVELOPMENT.md](DEVELOPMENT.md)
for directions on using the library locally.

A Quickstart and the API reference are available at the library's [documentation site][]
and in the `docs/` directory of the repository. Its API is documented in full in its [stub file][].

[documentation site]: https://warriorstar-orion.github.io/avulto/
[release]: https://pypi.org/project/avulto/
[stub file]: https://github.com/warriorstar-orion/avulto/blob/main/avulto.pyi

## License

Avulto is licensed under the GPL. See `LICENSE` for more information.

## Acknowledgements

Portions of Avulto are originally based on
[SpacemanDMM](https://github.com/SpaceManiac/SpacemanDMM), copyright Tad
Hardesty and licensed under the GPL.

Portions of Avulto are originally based on
[StrongDMM](https://github.com/SpaiR/StrongDMM), copyright SpaiR and licensed
under the GPL.
