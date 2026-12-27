# How SQUASHBOX works, and why

## What it is meant to be

A sandbox without goals. You get a stall full of things, a few living gourds and a handful of
tools, and whatever happens next is your doing.

- **It belongs to a genre, but it is its own game.** Ragdoll sandboxes share an idea: spawn, drag,
  break, wire up. The people, places, items, pictures, sounds, music, wording and layout here were
  all made for SQUASHBOX.
- **Slapstick, not gore.** Everybody is a vegetable. They leak juice, and switching off "Juice
  everywhere" in the settings turns even that into little stars.
- **Everything follows from what a thing is made of.** Shape, weight, balance, strength, fire,
  bullets and electricity all read the same pixels.
- **What is missing, players can add.** Without programming, and without leaving the game.
- **It has to be fast.** Building something silly should never be punished with a slide show.
- **Nothing to download but the program.** No image, sound or font files. Everything is computed.

## Living gourds

The one idea the rest hangs on: a patchfolk is a lantern, and the light in its head is its life.

- The **wick** burns as long as there is **juice**, a working **heart-seed** in the chest and a dry
  head. Water puts it out. A torch, a spark or a shot of zest lights it again.
- It is also how you read them from across the map: bright means well, flickering means trouble,
  dark means gone, for now.
- Every limb is a body with a muscle, which is a spring towards an angle. A pose is a list of 14
  angles. Standing, walking, sitting, getting up and flinching are all poses; nothing is played
  back from a recording, so everything can be interrupted by a truck.

The species differ in ways you can feel: butternuts are heavy and tough, melons burst, cucumbers
are slippery, luffas are sponges (they float until they are full, then they sink), calabashes are
nearly wooden, and the straw dummy is for testing (it has no wick, and burns very well).

## Pixels are the truth

Every sprite pixel stores a colour, how strongly it glows, and one of 15 materials. When something
is cut, burnt or shot, pixels are removed. Then:

1. `game/solid.rs` finds the connected pieces and turns each into convex shapes, with mass and
   balance point from the materials.
2. Joints, ropes and wires move to whichever piece they were attached to.
3. Pieces under five pixels turn into dust.

That is why a plank can be sawn in two and both halves balance properly, and why there is no list of
"broken versions" of anything. It is also why a picture is nearly enough to make a mod.

## Physics

Written for this game, in `src/phys`. Units are pixels: 32 to a metre, y down, 60 steps a second.

| Stage | How |
| --- | --- |
| Who might touch whom | two flat grids (moving, resting), rebuilt with a counting sort |
| Where exactly | separating axes and edge clipping, shared among up to eight threads |
| Solving | soft constraints, four sub-steps; contacts are coloured so that eight can be solved at once with AVX2, or SSE2 twice |
| Fast things | a ray along the path, so nothing tunnels through the floor |
| Rest | whatever settles is put to sleep and costs nothing |

A general-purpose engine would have worked. This one is smaller, has no dependencies, and is shaped
around thousands of small boxes that keep changing shape.

Nothing turns further than a quarter of a circle in a sub-step, and nothing moves faster than 250
metres a second. Knots of ropes and blades that pull against each other would otherwise wind
themselves up for ever.

## Liquids

A liquid is any number of small beads (`phys/fluid.rs`). Beads that are crowded push each other
apart, and beads close to each other drag each other along; how much of either makes the difference
between water and honey. All beads move at the same time, on all threads, and a neighbourhood that
has come to rest falls asleep until something stirs it.

What a liquid does lies in the game (`game/liquid.rs`): its colour, its heat, what it does to
whoever it touches, and what it turns into. Cement becomes a real object after ten seconds, with
the shape it has by then, and lava does as soon as it is cold. Since that is a picture like any
other, one can cut it, blow it up or weld something to it.

Three things were harder than they look:

- **Pushing bodies around.** Hundreds of beads press on a rubber duck at once, and none knows about
  the others. Adding that up would stop the duck ten times over and fling it back. So the liquid
  says how hard it pushes a body that stays where it is, and how much less that gets the more it
  gives way (`phys/press.rs`). The solver works out the rest, together with joints and contacts.
- **Floating at the right depth.** Beads leave gaps and don't get in everywhere, so with them alone,
  nothing would lie as deep as it should. In calm liquid their push is averaged, and the average is
  replaced by what is really true: the weight of the liquid that would be there instead
  (`phys/fluid/still.rs`). Splashes and waves are left to the beads.
- **Walking.** Legs that wade feel only part of it, or nobody would get through a puddle.

Where there is a graphics card, it works out how the beads move once there are enough of them to be
worth the trip (`phys/fluid/mill.rs` and `gpu/flow.wgsl`). It gets the beads and the solid shapes
around them, and hands back within the same tick where the beads went and what they pushed. So
everything else, from chemistry to saving, neither knows nor cares. The game keeps an eye on who is
quicker and asks that one. Bodies, joints and contacts stay on the processor: they are solved one
after the other, each building on the last, which is just what a graphics card is bad at.

The ponds and lakes of the places are painted, not poured: a surface with waves, and a lift for
whatever is below it. Mill Pond alone would take thirty thousand beads.

## What grows

A seed that lies on something looks for a spot, takes root, and grows piece by piece
(`game/plant.rs`). Every piece is an object with a body, held to the one below it by a joint that
gives way. So a beanstalk sways, an oak can be felled, and what is cut off falls down. Water makes
plants grow faster, and toxic waste faster still, in colours nobody has ordered.

## In your hand

What you pick up hangs from the pointer. Once you turn it with A or D, it stays the way you turned
it, and it doesn't swing or spin.

Fixing the angle at the one point where it is held would leave the weakest joint to keep everything
straight. So the hand carries all of it at once instead: limbs, whatever they hold, wheels, things
welded on (`steady` in `game/tools.rs`). Every part is pushed just enough to follow the pointer and
keep its place, and never much harder than its own weight, so that nothing gets crushed against the
floor. If something is in the way, the hand gives way.

A weapon that is meant for somebody used to shove them out of reach. So whatever has a grip and comes
slowly towards a free hand counts as an offer, not as a blow (`offer`, in the same file): it passes
through whoever it is for until they have it, or until it has been pulled back and is clear of them.
A swing or a stab is faster than that and lands as usual.

## Drawing

The world is drawn at one buffer pixel per world pixel, usually
about 640 by 360, in parallel bands (`gfx/view.rs`):

1. scenery, painted rooms, ground, liquids, sprites, particles: colour plus an id for each pixel
2. outlines and rim light, worked out from the ids, so edges stay crisp at every angle
3. a light map at a quarter of the resolution, dithered back up

The beads of a liquid are never seen. Each adds a round hill to a landscape, and wherever that is
high enough there is liquid; the edge of it gets a bright line.

The result is scaled to the window, and the interface goes on top at its own scale. On the
processor this takes one or two milliseconds a frame on a recent desktop.

With a graphics card, the same steps run there, through Vulkan (`src/gpu`). The processor's version
is the one that counts: a test paints every place both ways and compares the pictures pixel by pixel.
If there is no card, if it is switched off in the settings or if it gives up in the middle of a
game, the processor takes over in a fresh window.

## Places

Twenty-four, all written as code: ground from curves and boxes, more than 200 kinds of furniture to
paint into the background, lamps, water, weather, and things that stand around for real. Even large
ones are there at once, because the ground is only painted where somebody looks.

The Wildlands (`game/wild.rs`) are put together from a number: hills, lakes, gorges, houses, towers,
tunnels, floating islands and more, in one of several kinds of country. The same number always gives
the same land, on every system. Tests grow many of them and make sure that the ground has no holes,
that there is a place to stand, and that the furniture stays where it is.

Those the player builds are places of a mod. What the editor paints is a drawing made of letters, one
for every square of 32 pixels, and all the rest are single lines (`app/workshop/builder.rs`). While
the brush is down only squares are shown. When it is let go, the text is changed, read again, and the
world is put up anew, all between two frames. So what one sees while building is what the text says,
and nothing else.

## Sound and music

114 effects are built from oscillators, noise and filters at start-up, in parallel
(`audio/bank.rs`). The three tunes are written as text in `audio/music.rs` and played by a tiny
synthesised band. The mixer handles 56 voices, pan, distance, echo per map, and drops the pitch in
slow motion. When the window is minimised or the screen goes to sleep, the world waits and the sound
fades out.

## Signals

Wires carry on or off, once per tick, from batteries, buttons, plates and sensors through gates and
latches to machines. A machine without wires is switched by hand. With wires, the wires decide.
Radios do without wires, and key switches listen to J, K, L, U, I and O.

## Mods

A mod is a folder with a `mod.txt` and maybe pictures. MODDING.md explains how to write one. This is
how it is read:

1. `mods/text.rs` splits the text into sections, settings and rules, and remembers the line of each.
2. `item.rs`, `liquid.rs`, `folk.rs`, `place.rs` and `rules.rs` next to it turn those into the same
   structures the game's own things are made of. There is no second kind of item, and that is why a
   mod can build on anything, replace it, or be built upon.
3. The game gets a new list of everything there is, in one go (`catalog::install`).

**A mod can't break anything.** It is not a program, only sentences the game understands, so it can
neither read your files nor go online. Every number is held within what the game can stand, a rule
can't start more than so many things at once, and whatever makes no sense is left out and shown with
its line. Tests throw thousands of damaged and nonsensical mods at the game to keep it that way.

**Mods come and go while the world runs.** Items are numbers inside the game, and the numbers change
with the list. So the world is saved, the list replaced, and the world loaded again, all in memory
and between two frames. Things that are gone by then are left out.

**The Workshop writes that same text.** Painting, choosing from lists and typing are three ways to
change one file, and it never touches lines it doesn't have to. Whoever writes by hand can go on in
the Workshop and back, and their comments and blank lines are still there. The lists in it, the help
next to every line and the reference in MODDING.md all come from the tables the mods are read with,
so they can't drift apart.

## Files

- `last.sqsh` is the world you left (or the last autosave, one a minute), `quick.sqsh` is F5,
  `scenes/` holds what you saved by name, `keepsakes/` your saved contraptions, `pictures/` F12.
- `mods/` holds your mods as folders or zip files, `shared/` the ones you packed with Share, and
  `thrown away/` the ones you deleted or replaced, in case you miss them.
- Untouched sprites are stored by name, damaged ones with their exact pixels, run-length coded.
- Files are written next to the old one first and then swapped in, so a power cut never leaves half
  a file. Damaged files are refused, never crashed on.

## Layout of the code

| Folder | What is in it |
| --- | --- |
| `src/phys` | rigid bodies, joints, contacts, liquids |
| `src/game` | the rules: items, patchfolk, damage, fire, water, signals, plants, places, saving |
| `src/mods` | reading mods, and the examples and tests for that |
| `src/gfx` | sprites, terrain, scenery, the renderer, the font, PNG |
| `src/art` | every picture, drawn in code |
| `src/audio` | every sound and tune, and the mixer |
| `src/app` | camera, tools, menus, settings: the game as the player sees it |
| `src/app/workshop` | the Workshop |
| `src/zip.rs` | packing and unpacking |
| `src/main.rs` | the window and the clock |
| `src/sound.rs` | the way to the sound card |
| `src/gpu` | the same drawing, and the movement of liquids, on a graphics card |

Everything except the last three is a library without any dependencies, and the same on every system.

## One game, four systems

| | Windows | macOS | Linux | FreeBSD |
| --- | --- | --- | --- | --- |
| Window, mouse, keys | `winit` | `winit` | `winit`: Wayland or X11 | `winit`: X11 or Wayland |
| Pixels in it, without a graphics card | `softbuffer` | `softbuffer` | `softbuffer` | `softbuffer` |
| Graphics card | `wgpu` on Vulkan | only the processor for now | `wgpu` on Vulkan, not tried yet | the same as Linux |
| Sound | `cpal` | `cpal` | ALSA, if there is any | `/dev/dsp` |
| When to draw | the desktop says when | a clock | Wayland says when, else a clock | the same |

Linux and FreeBSD programs look up the system's window and sound libraries when they start. So it
takes no extra packages to build them, and one program runs on many versions.

## Adding an item to the game itself

For most things a mod will do. To make one part of the game:

1. Draw it: a new arm in `art/props3.rs`, facing right. Pick materials that make sense, because that
   is already most of its behaviour.
2. List it: one line in `game/catalog.rs` with its shelf, key, name, description and `Act`.
   `Plain` is enough for anything without a switch.
3. If it does something new, give it an `Act` and write that in `game/gear2.rs`.
4. Put what its description promises into a test in `game/tests/gadgets.rs`.

The tests spawn every item both ways round, switch it on, knock it about, and run every menu command
on it, so most mistakes show up with `cargo test`.

## How it is tested

- Little physical scenes with expected outcomes: towers stand, ropes hold, folk get up again, water
  lies level, and a log lies as deep in it as it is heavy.
- **Well over a hundred scenes that take the labels at their word.** Does the hatchet split logs?
  Does metal stop small bullets? Do luffas soak up water? Does cement hold on to whoever stands in
  it? Every promise in an item's description is tried out, and so is every step a rule can have.
- **A monkey** that presses random keys and buttons in the whole program, and two more that live in
  the Workshop.
- **A clumsy builder** that ties, cuts, burns, copies, undoes and reloads whatever is lying around.
  Every few moves the world is saved, loaded and compared. `SQUASHBOX_SOAK=20 cargo test clumsy`
  keeps it busy for longer. It has found most of the interesting bugs.
- **Nonsense.** Damaged save files, damaged pictures and zip files, and mods made of random words.
- The examples in README.md and MODDING.md are read out of the text and tried.
- `squashbox --shot DIR` renders scripted scenes for checking the look by eye.
