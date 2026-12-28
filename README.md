# SQUASHBOX

**A sandbox full of living gourds and bad ideas.**

![The title screen](docs/title.png)

SQUASHBOX is a free, open-source ragdoll physics sandbox in pixel art, written in Rust, for Windows,
Linux, FreeBSD and macOS. There are no goals and no score. Open the stall, take things off the
shelves, and see what happens to the pumpkins. If something is missing, make it yourself: the game
comes with a workshop for that.

It belongs to a genre you may know, but it is its own game: the characters, places, items, pictures,
sounds, music and rules were all made for it, and it is not connected to any other game.

## The patchfolk

Everybody here is a vegetable with a candle in its head, and **the light is their life**. Bright
means well, flickering means trouble, dark means gone, for now. Water puts them out, and fire lights
them again. They leak juice, not blood.

| | |
| --- | --- |
| **Pumpkin** | the standard patchfolk |
| **Butternut** | heavy, tough, hard to push over |
| **Melon** | bursts |
| **Cucumber** | slippery |
| **Luffa** | a sponge: floats until it is full, burns when it is dry |
| **Calabash** | nearly wooden, shrugs off small bullets |
| **Straw** | the test dummy |

![Fire, juice and flying crates](docs/mayhem.png)

## What is in the box

- **249 things on eleven shelves**: blades, guns, booms, machines, signals, potions, liquids, seeds,
  building parts and odds and ends.
- **Damage down to the pixel.** Everything can be cut, shot, burnt and blown apart, and every piece
  becomes a real object with its own weight and balance.
- **Contraptions.** Tie, weld, hinge and spring things together, then wire batteries, buttons,
  sensors and logic gates to motors, saws, magnets and thrusters.
- **Fire, water, ice, electricity**, and what they do to each other.
- **Collision and weight** can be switched off for anything, and on again.
- **Save whole scenes**, or keep a single contraption for later.
- **[Places of your own](#build-a-place)**, painted and furnished right in the game.
- **[Mods](#make-your-own)**, made inside the game or with a text editor. Three come along to learn
  from.
- **Nothing but one small program.** Every picture, sound and tune is made by the code when it
  starts.

![Wires, lamps and a saw in the Root Cellar](docs/machine.png)

## Liquids

![Water, toxic waste, milk, and lava for the crates](docs/liquids.png)

Choose one of fourteen and hold the button. They run downhill, fill whatever holds them, carry boats
and put out candles.

- **Water**, **milk** and **juice** do what you would expect. Patchfolk run on juice.
- **Slime** and **honey** are in no hurry. **Glue** makes things stick to whatever they touch.
- **Cement** is runny at first and hard as stone after ten seconds. Whoever stands in it stays.
- **Nitroglycerine** goes off when it lands too hard, gets hot or gets shot.
- **Lava** melts, burns and lights up the dark. It turns to rock as it cools, and faster in water.
- **Toxic waste** glows. Folk wilt in it, plants go wild.
- **Lamp oil** burns on water, **acid** eats through nearly everything, **quicksilver** carries
  anvils, and **liquid cold** freezes whatever it runs over.

Pour them by hand, or let taps, pumps, sprinklers and a cement mixer do it. Drains take them away
again.

## Seeds

![One of everything that grows](docs/garden.png)

Drop a seed and wait, or water it if you can't. A pumpkin seed grows a pumpkin, legs and all. Others
turn into oaks to fell, a beanstalk that keeps going up, cactuses, sunflowers, glowing mushrooms, a
bush that bears live pinecones, and the snapper, which bites.

## Twenty-four places

![All places at once](docs/places.png)

A farmhouse without a front, a fair with a roller coaster, a haunted manor, a castle with a hatch in
front of the throne, a temple that doesn't want visitors, a volcano, a space station, a house on the
bottom of the sea, a skyscraper with thirty-two floors, a kitchen made for giants and more. The last
one is different every time: the **Wildlands** grow from a number or a word, and the same word
always grows the same land. Tell a friend yours.

## Build a place

![Somebody is moving in](docs/editor.png)

Choose **Make a place**, begin with a meadow, a cave, a house or nothing at all, and you are in the
middle of it with a brush in your hand. Paint ground and water, set down things and folk, hang up
lamps and pictures, and choose the sky and the weather. **Try it out** lets time go on, and **M**
gives you the brush back. There is nothing to type and nothing to save, and you can send your places
to your friends.

## Make your own

![A toaster in the Workshop](docs/workshop.png)

Press **M** and make a mod: items, guns, machines, liquids, patchfolk, whole places. Paint them
pixel by pixel, say what every colour is made of, and give them rules. A rule is a sentence:

```rules
when hit 300: say "Ouch!", spawn duck up 200
when used: toggle, sound Click
always: if on, heat 40 near 60
when broken: splash lava 60
```

Try it at once, change it, try again: the world keeps running meanwhile. You can also write mods
with any text editor and paint with any program. A mod is a folder with a text file in it, and maybe
some pictures. To share one, make a zip file of it with **Share**. To add one, drop it onto the
window or put it into the folder with your mods.

**[How to make mods](MODDING.md)** begins with five minutes in the Workshop and ends with lists of
everything there is.

## Play

There is nothing to install. [Download it](https://github.com/DobryZiomek/squashbox/releases), unpack
it and start it. Version 0.4.0 is for Windows. For the other systems there is still 0.3.0, which has
sixteen places, no place editor, and leaves the graphics card alone.

| System | Start | Needs | Tried on |
| --- | --- | --- | --- |
| Windows | `squashbox.exe` | Windows 10 or 11 | Windows 11 |
| Linux | `./squashbox` | Ubuntu 22.04, Debian 12, Fedora 35 or newer (glibc 2.34) | Debian 12, with Wayland and X11 |
| FreeBSD | `./squashbox` | FreeBSD 14 or newer | FreeBSD 15.2: all tests, and version 0.2.0 with X11 |
| macOS | `Squashbox.app` | macOS 11 or newer, Apple or Intel processor | **nothing yet**, see below |

- **Windows** may say that it protected your PC, because the program isn't signed. Choose "More
  info", then "Run anyway".
- **Linux** and **FreeBSD** programs are for 64-bit Intel and AMD processors. Every desktop has the
  libraries they need. On a bare FreeBSD, get them with
  `pkg install libX11 libXcursor libXi libxkbcommon xkeyboard-config`.
- **The Mac app is an experiment.** It was put together without a Mac, and nobody has started it so
  far. If it doesn't work, [build it yourself](#build-it-yourself), and please say what happened.
  Macs also refuse unsigned apps at first: try to open it once, then allow it under System Settings,
  Privacy & Security.

| Key | |
| --- | --- |
| Left button | drag, place, pour, use the tool |
| **A D** | **turn what you are holding.** It stays the way you turned it. Q and E do the same |
| Right button | menu on a thing, or drag to look around |
| Wheel | zoom |
| W A S D, arrows | look around (Shift: faster) |
| Q | another one of the last thing |
| F | use it, or hold to keep firing |
| R | turn around |
| **N, B** | **collision off, weight off,** or on again |
| G | freeze (Shift: everything attached as well) |
| C, X, Z | copy, delete, undo |
| M | mods and the Workshop |
| Tab | open or close the stall |
| 1 to = | hand, rope, rod, spring, weld, hinge, signal wire, shears, match, water, spark, broom |
| J K L, U I O | work the key switches in your contraptions |
| Space, . , T | stop time, one tick, slow motion |
| F5, F9 | quick save, quick load |
| F3, F11, F12 | speed figures, whole screen, take a picture |
| H, Esc | this list, back |

Too messy? Switch off "Juice everywhere" in the settings and it turns into little stars.

![Mill Pond](docs/pond.png)

## Build it yourself

You need [Rust](https://www.rust-lang.org/tools/install). Then, in this folder:

```sh
cargo run --release
```

It is the same on every system. Linux also needs a C compiler such as `gcc`, because Rust uses it to
put programs together, but no development packages for the window or the sound. This should get you
a program for other processors, too, such as the one in a Raspberry Pi, but nobody has tried that.

Run the tests with `cargo test`, more than 350 of them. All pass on Windows. Version 0.3.0 has also
passed the ones it had on Linux and FreeBSD.

## How fast it is

If there is a graphics card that knows Vulkan, it draws the picture and moves the liquids. The
settings have a switch for that. But none is needed: on the processor alone, one frame, physics and
drawing together, usually takes one to five milliseconds, and at 60 pictures a second there is room
for 16.7. Measured without a graphics card on a Ryzen 9 9950X3D with eight threads:

| Scene | Moving parts | One step of the world | Slowest step | Drawing at 1080p |
| --- | ---: | ---: | ---: | ---: |
| 60 patchfolk walking about | 857 | 0.33 ms | 0.57 ms | 0.56 ms |
| 200 patchfolk in a heap | 2,805 | 1.20 ms | 1.75 ms | 1.45 ms |
| 1,500 crates and ten powder kegs | 2,885 | 1.38 ms | 3.86 ms | 1.46 ms |
| 150 hay bales on fire | 166 | 0.39 ms | 2.90 ms | 1.20 ms |
| 20 rifles against 40 patchfolk | 613 | 0.57 ms | 1.15 ms | 0.80 ms |
| 80 patchfolk downtown | 1,232 | 0.61 ms | 1.14 ms | 1.10 ms |
| 11,000 drops of water and 60 crates | 11,065 | 2.40 ms | 3.27 ms | 2.02 ms |
| Lava, nitroglycerine, cement, slime and 20 patchfolk | 6,280 | 1.97 ms | 7.27 ms | 0.99 ms |

Physics alone manages 10,000 tumbling objects in 4 ms, and next to nothing once they lie still.
Zoomed all the way out, drawing takes 4 to 10 ms. `squashbox --bench` measures your own computer.

## Where your worlds are

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\Squashbox` |
| Linux, FreeBSD | `~/.local/share/squashbox` |
| macOS | `~/Library/Application Support/Squashbox` |

Your mods are in there, too, in the folder `mods`. All files are the same everywhere, so you can
carry them from one system to another. To take everything with you on a stick, make a folder called
`squashbox-data` next to the program and it will use that instead. The world is saved every minute
and when you leave, and Continue on the title screen brings it back.

## For the curious

[How it works, and why](docs/DESIGN.md) covers the physics, the liquids, the drawing, the sound, how
mods are read and how to add items to the game itself. The program can also show its workings:

```text
squashbox --bench            measure how fast it runs here
squashbox --check [SECONDS]  open the real window for a moment and time the frames,
                             first with the graphics card and then without
squashbox --shot DIR [NAME]  render the scripted scenes, or just one
squashbox --pictures DIR     render the pictures in this file
squashbox --sheet DIR        render every sprite
squashbox --wav DIR          write every sound and tune as a WAV file
squashbox --icon FILE        write the icon: .ico for Windows, .icns for macOS, or .png
squashbox --guide FILE       write the guide to making mods into a .txt
```

## Licence

SQUASHBOX is free software under the [MIT licence](LICENSE), and that includes its pictures, sounds
and tunes. Use them, change them, share them. What you make with it is yours.

The game itself uses no libraries. The window and the pixels in it come from
[winit](https://github.com/rust-windowing/winit) and
[softbuffer](https://github.com/rust-windowing/softbuffer), the way to the graphics card is
[wgpu](https://github.com/gfx-rs/wgpu), and sound on Windows and macOS goes
through [cpal](https://github.com/rustaudio/cpal). They and everything they bring along are listed
with their licences in [THIRD-PARTY.txt](THIRD-PARTY.txt), for all four systems. It belongs next to
the program whenever you pass it on.

![The Moon Garden](docs/moon.png)
