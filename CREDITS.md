# Credits

What Qooked takes from others, with source and licence. The files in `assets/qooked` have a list of their own: [assets/qooked/CREDITS](assets/qooked/CREDITS).

## Photographed skies

`tools/get-skies.sh` fetches them; they are not part of this repository. All are from [Poly Haven](https://polyhaven.com), licence
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).

| Name in the game | Panorama | By |
|---|---|---|
| moon | [Kloppenheim 02 (Pure Sky)](https://polyhaven.com/a/kloppenheim_02_puresky) | Greg Zaal; sky edits by Jarod Guest |
| night clouds | [Kloppenheim 07 (Pure Sky)](https://polyhaven.com/a/kloppenheim_07_puresky) | Greg Zaal; sky edits by Jarod Guest |
| storm | [Overcast Soil (Pure Sky)](https://polyhaven.com/a/overcast_soil_puresky) | Sergej Majboroda; sky edits by Jarod Guest |
| dusk | [Belfast Sunset (Pure Sky)](https://polyhaven.com/a/belfast_sunset_puresky) | Dimitrios Savva (photography), Greg Zaal (processing); sky edits by Jarod Guest |

## Methods in the sky and the fog

No code was copied for these.

- Sky light blurred for each roughness: Brian Karis, "Real Shading in Unreal Engine 4", 2013; Jaroslav Křivánek and Mark Colbert, "GPU-Based Importance Sampling", GPU Gems 3, chapter 20
- `.hdr` files: Greg Ward, "Real Pixels", Graphics Gems II, and the file format notes of Radiance
- Sunlight in mist: L. G. Henyey and J. L. Greenstein, "Diffuse radiation in the galaxy", 1941

## The trailer

`tools/film` makes it out of pictures and sounds of our own engine.

- Maps, monsters, sounds and music (`track02`): [LibreQuake](https://github.com/lavenderdotpet/LibreQuake), BSD 3-clause licence, copyright
  2019-2023 contributors to the LibreQuake project. Its credits name Futuretime23, Markie Music and John S. Weekley (PRIMEVAL) as
  musicians, but not who made which track.
- The sky over the castle: `moon` from the table above.
- Letters: [Cantarell](https://gitlab.gnome.org/GNOME/cantarell-fonts), SIL Open Font License 1.1. The font is not part of this
  repository. The name QOOKED is drawn by our own program.
