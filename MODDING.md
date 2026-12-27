# Making mods for SQUASHBOX

A mod adds things of your own to the game: items, guns, machines, liquids, folk and whole places. It
is a folder with a text file in it, and maybe a few pictures. There is nothing to install and nothing
to program. Whoever can write `when used: explode 120` can make a bomb.

There are two ways to do it, and you can change from one to the other whenever you like, because
both write the same file:

- **In the Workshop**, which is part of the game. Paint, choose from lists, and try it out at once.
- **By hand**, with any text editor and any program that paints.

Three mods come with the game. Nothing in them is special, so open them, look how it is done, and
change whatever you want. You get a copy of your own.

- **Kitchen Chaos** is a good one to begin with: bread that turns into toast, batter that hardens
  into pancakes, and a pressure cooker.
- **Mad Lab** is about things that count, roll dice, talk and send signals.
- **Sky Harbour** flies. It also shows pictures from files, and a place that is written in numbers.

What is in here:

1. [Five minutes in the Workshop](#five-minutes-in-the-workshop)
2. [By hand](#by-hand)
3. [Pictures](#pictures)
4. [Items](#items)
5. [Rules](#rules)
6. [Liquids](#liquids)
7. [Folk](#folk)
8. [Places](#places)
9. [Pass it on](#pass-it-on)
10. [If something doesn't work](#if-something-doesnt-work)
11. [Everything there is](#everything-there-is), the lists to look things up in

## Five minutes in the Workshop

1. Choose **Mods** on the title screen, or press **M** while you play. Click **New mod** and give it
   a name. There is a first thing in it already, a box that says hello.
2. Click **New thing**, call it "Laser Banana", and choose **Paint a thing**. You could also start
   with a copy of something from the game: that is **Like another thing**.
3. On the tab **Picture**, paint it. The left button paints, the right button wipes, and the wheel
   brings it closer. Below the colours you can say **what a colour is made of**. That decides how
   heavy it is, how it sounds, how it breaks and whether it burns.
4. On the tab **Details**, give it a weight, say where a hand holds it, or turn it into a gun. The
   three dots at the end of a line open a list to choose from.
5. On the tab **Rules**, say what it does by itself: first what it waits for, then what happens.
6. **Try it** puts it into the game. Click wherever you want to have it. **M** leads back to the
   Workshop.

Everything is saved by itself, and Undo takes back the last 200 steps. The tab **Text** shows what
you have really been writing all the time. The rest of this file is about that.

## By hand

**Mods**, then **Folder**, opens the folder with your own mods. Every folder in it is one mod, and
needs a file called `mod.txt`. This is a whole mod:

```mod
name = Fruit Salad
author = Somebody
version = 1
about = Fruit with side effects.

# Notes like this one are for people. The game doesn't read them.
[item hard_apple]
name = Hard Apple
about = One of these a day keeps everybody away.
made of = metal
weight = 3
grip = 4 5
|....nn...|
|....n....|
|.rrrnrrr.|
|rwwrrrrrr|
|rwrrrrrrR|
|rrrrrrrrR|
|rrrrrrrRR|
|.rrrrrRR.|
|..RR.RR..|
when hit 200: sound Bell, sparks 8
```

- First come a few lines about the mod itself.
- A line in square brackets begins something new: `[item ...]`, `[liquid ...]`, `[folk ...]` or
  `[place ...]`. The word behind it is a short name without spaces. Other things use it to speak of
  this one.
- `weight = 3` says something about it. The order of these lines doesn't matter.
- Lines between bars are its picture. Every letter is one pixel.
- Lines that begin with `when`, `every` or `always` are rules.

Save the file, then click **Read again** on the page with the mods. If there is something the game
doesn't understand, it says so there, and in which line.

Some things to know about numbers and words:

- Lengths are in **pixels, 32 to a metre**. A pumpkin is 64 tall. Places on a picture are counted
  from its upper left corner, first to the right, then down.
- Weights are in kilograms, times in seconds, temperatures in degrees Celsius, and speeds in pixels
  a second. You can write that behind the number if you like: `3 kg`, `0.5 seconds`, `80%`.
- Capital letters make no difference, except in pictures.
- Colours are names such as `red`, `dark green` and `light blue`, or `#ff8800`.
- Everything after a `#` is a note, unless it is a colour. Put quotes around a text that needs one:
  `name = "Banana #2"`.

## Pictures

### Drawn with letters

A dot or a space is empty. These letters have colours already, and capital letters are the same,
only darker:

<!-- list: letters -->

`a` grey, `b` blue, `c` cyan, `g` green, `i` ice, `k` black, `n` brown, `o` orange, `p` pink, `r`
red, `s` metal, `t` tan, `v` violet, `w` white, `y` yellow

<!-- end of list -->

Any letter can be something else. Behind the colour you can say what it is made of, and how much it
glows:

```mod
[item glow_stick]
name = Glow Stick
made of = rubber
weight = 0.2
colour a = #e8ffe0 glass
colour g = lime glass glow 90
|gg....|
|ggg...|
|.agg..|
|..agg.|
|...kkk|
|....kk|
```

`made of` is for all letters that say nothing about it themselves. Without it they are wood.

### From a file

`picture = phone.png` takes a PNG file from the folder of the mod. Whatever is see-through there is
empty. All of it is made of what `made of` says, but colours can be picked out:

```
picture = phone.png
made of = rubber
colour #9ad0ff = #9ad0ff glass glow 60
```

You can also drop a PNG file on the window while its thing is open in the Workshop.

### Good to know

- The largest picture is 400 pixels wide and high. `size = 200%` makes it larger or smaller than it
  was drawn, and `tint = purple 60%` colours all of it.
- Weight, balance and shape come from the pixels. A hammer with a head of iron and a handle of wood
  swings like one. `weight = 12` makes all of it heavier or lighter.
- All pixels have to hang together, at least by their corners. Loose ones are left out, and the game
  tells you how many.
- Everything can be cut, burnt and shot to pieces, just like the game's own things. You don't have to
  do anything for that.

## Items

### Take something that is there already

With `like`, everything comes from another item: its picture, what it does, where the hand goes. You
only write down what is different.

```mod
[item big_iron]
name = Big Iron
about = A revolver for two hands.
like = revolver
size = 150%
power = 700
kick = 1200
sound = Cannon

[item ghost_duck]
name = Ghost Duck
about = Use it to let it through walls.
like = duck
tint = light blue 80%
light = 60 cyan always
when spawned: weightless
when used: ghost toggle, sound Squeak 60% 60%
```

An item with rules of its own doesn't take over the rules of the other one.

`replaces = duck` goes further: your item takes the place of the game's duck, everywhere. In the
stall, in the places, and in worlds that were saved long ago.

```mod
[item angry_duck]
name = Duck
replaces = duck
when picked up: say "Quack!", shock 0.3 them
```

What you can write behind `like` is on [the list of all items](#items-of-the-game). The name on the
shelf works as well. For something from another mod, put the name of its folder in front:
`like = Kitchen Chaos/toast`. If you call something "duck" yourself, `game/duck` is the old one.

### In the hand

`grip = 6 9` is where a hand holds it. Only things with a grip can be given to somebody. With
`aimed` at the end they point it at whatever they look at.

`sharp` is for edges, `point` is for tips: where the tip is, which way it points, and how deep it
goes.

```mod
[item skewer]
name = Skewer
about = Dinner is on it soon.
made of = metal
grip = 2 2
sharp = 0.3
point = 25 1 right 18
|nnnnn.....................|
|nnnnnaaaaaaaaaaaaaaaaaaaaa|
|nnnnn.....................|
```

### Put together

`part` fastens another item to it, `wheel` is a shorter way to write that for wheels, and `engine`
drives them when it is used.

```mod
[item soapbox]
name = Soapbox Racer
about = It has a bell instead of brakes.
wheel = 8 10 small
wheel = 31 10 small
part = bell 37 3 weld
engine = yes
|nnnn....................................|
|nttn....................................|
|nttn....................................|
|nttn....................................|
|nttnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn|
|nttttttttttttttttttttttttttttttttttttttn|
|nrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrn|
|nttttttttttttttttttttttttttttttttttttttn|
|nnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn|
```

A part can be fixed with `weld`, `hinge`, `rope` or `spring`. For ropes and springs, two more numbers
say where they end: `part = balloon 5 0 rope -8 -44`.

### Guns, bombs and bottles

A gun fires bullets, but also flames, lightning, any liquid, or any item at all. Start with
`like = pistol` or some other gun, and change it from there.

```mod
[item duck_launcher]
name = Duck Launcher
about = Delivers ducks. Fresh, and very fast.
like = shotgun
gun = throw duck
shots = 1
speed = 1100
sound = Cannon

[item hot_soup]
name = Hot Soup
about = Pull, throw, duck.
like = pinecone
tint = orange 60%
bomb = splash lava
fuse = 3
reach = 160

[item milk_jug]
name = Milk Jug
about = Spills when it breaks.
made of = glass
holds = milk
window = 2 3 6 7
grip = 5 3
|...aaaa...|
|...awwa...|
|..aawwaa..|
|.awwwwwwa.|
|.awwwwwwa.|
|.awwwwwwa.|
|.awwwwwwa.|
|.awwwwwwa.|
|.awwwwwwa.|
|.awwwwwwa.|
|.aaaaaaaa.|
```

`window` is the part of the picture where one sees the liquid.

## Rules

A rule says what a thing waits for, and what happens then.

```rules
when used: say "Stand back!", wait 2, explode 120
when touched by folk: push up 600 them, sound Boing
when hot 90: smoke 8, break
every 3 seconds: if chance 30%, say "Is anybody there?"
```

The steps happen one after the other. If a rule gets long, give every step a line of its own and
move them to the right a little:

```rules
when used:
    say "Stand back!"
    wait 2
    explode 120
```

### Only if

`if` lets the rest of its rule happen only if something is so, and `unless` only if it isn't. There
can be several of them, and then all have to be true. Write two rules for an "or".

```rules
when touched by folk: if on, unless chance 50%, shock 1 them
when used: if held, if folk near 100, scare 200, sound Yell
```

### Who

Many steps can say whom they mean: `me` is the thing itself, `them` is whoever set off the rule,
`near 100` is everything within 100 pixels, and `folk 100` is all folk within 100 pixels. For a rule
that nobody set off, `them` is whoever holds the thing, or stands on it.

### On and off

`toggle`, `switch on` and `switch off` switch a thing, and `if on` asks. A light, for example, only
shines while it is on.

```rules
light = 160 yellow
when used: toggle, sound Click
every 0.5 seconds: if on, if chance 10%, sound Zap 30%, sparks 3
```

Wires from the game work, too. `when signal` is for signals that come in, and `signal 0.5` sends one
out for half a second.

### Numbers

A thing can remember up to six numbers. `add` counts, `set` starts again, `roll` throws dice, and a
name in curly brackets shows the number in a speech bubble.

```rules
number lives = 3
when hit 250: add lives -1, sound Squeak, say "{lives} left"
when hit 250: if lives < 1, wait 0.5, say "Ow.", break
```

Rules that wait for the same thing are tried from top to bottom. That is why this works:

```rules
number luck = 0
when used: roll luck 1 3
when used: if luck = 1, spawn duck 3 up 300
when used: if luck = 2, blast 90 sparkle
when used: if luck = 3, say "Not today."
```

### All the time

`always` is for things that go on and on. Amounts count per second there: `always: heat 20 near 40`
makes everything around it 20 degrees hotter every second. Things that can't be done by halves, such
as `spawn` or `zap`, happen ten times a second.

Pushes are like that as well. Gravity pulls with 314, so `always: push up 314` floats, and more than
that flies. This is easier with three steps that were made for it: `weightless` takes the weight
away, `balance` keeps a thing upright, and `brake 70%` makes the air thick for it. The slower it
brakes, the faster it gets.

```rules
when spawned: weightless
when used: toggle, sound Click
always: balance, brake 70%
always: if on, push to mouse 300
```

### Turn into something else

`become` turns a thing into another one, right where it is. That makes toast out of bread:

```mod
[item dough]
name = Dough
made of = cloth
weight = 0.6
|...wwwwww...|
|.wwwwwwwwww.|
|wwwwwwwwwwww|
|wwwwwwwwwwwA|
|.AAAAAAAAAA.|
when hot 90: become loaf, sound Pop, steam 6

[item loaf]
name = Loaf of Bread
like = dough
tint = #b06a2c 70%
when hot 200: become ashes

[item ashes]
name = Ashes
shelf = hidden
like = dough
made of = coal
when hit 100: crumble
```

Two things that become each other again and again are a moving picture. Have a look at the pigeon in
the Sky Harbour: one picture has its wings up, the other one has them down.

### Good to know

- `when hot 90`, `when touched by folk` and others like them happen once, when it begins. They happen
  again when it stops and begins anew.
- What a step makes, breaks or sets off is there a moment later, not within the same rule. Put a
  `wait 0.1` in between if the next step needs it.
- One thing can do a lot, but not everything at once: no more than 40 new things a moment, for all
  rules in the world together.
- Rules only reach what is in the game. A mod from a stranger can blow up your pumpkins, but it can't
  touch your files.

## Liquids

```mod
[liquid banana_milk]
name = Banana Milk
about = Full of pep.
like = milk
colour = #f6e27a
does = zest

[liquid jelly]
name = Jelly
about = Runs about for five seconds, then it is dessert.
colour = red
see-through = 45%
thick = 50%
wobbly = 70%
hardens after = 5
into = jelly_cube

[item jelly_cube]
name = Jelly Cube
made of = rubber
bounce = 0.8
weight = 2
|rrrrrrrrrrrr|
|rpprrrrrrrrr|
|rprrrrrrrrrr|
|rrrrrrrrrrrr|
|rrrrrrrrrrrr|
|rrrrrrrrrrrr|
|rrrrrrrrrrrr|
|rrrrrrrrrrrR|
|rrrrrrrrrrRR|
|RRRRRRRRRRRR|
```

A new liquid gets its place on the shelf with the liquids, where one pours it. Items can hold it
(`holds`), guns can spray it (`gun = liquid jelly`), rules can pour it and places can have pools of
it.

`does` is what happens to whatever it touches, and [the list](#what-liquids-and-potions-do) is the
same one as for potions. `heat` is how hot it is when it is poured, `hardens after` counts seconds,
and `hardens below` waits until it has cooled down to so many degrees.

## Folk

```mod
[folk banana]
name = Banana
about = Slips on itself.
like = cuke
skin = yellow
limbs = brown
inside = cream
juice = #fff07a
pattern = smooth
face = 3
friction = 0.1
voice = 140%
```

The game paints them by itself, from these colours. If you would rather do that yourself, paint over
them on the tab **Picture** in the Workshop: that makes a PNG file with all their parts on it, and
the line `picture = banana.png`. You can go on with that file in any other program, as long as it
stays the same size.

## Places

### Built in the game

This is the easiest way, and there is nothing to type. Press **Esc** and choose **Make a place**, or
click the first card on the page with all places. Say what it is called, how large it is, and what it
begins with: a meadow, a cave, a house, islands in the air, or nothing at all. Then you are in the
middle of it, with the tools on the left.

- **Ground and liquids**: paint them, draw lines and boxes, or fill up a gap. The eraser digs holes.
  **Q** and **E** change how wide the brush is, and **More** shows everything there is to paint with.
- **Things and folk** are there whenever somebody comes to this place. They stand on the ground by
  themselves. With **Shift** they stay in mid-air.
- **Decorations**, **lamps**, **steam and flames** make it look like somewhere. Where a **back wall**
  is behind it, one is indoors: it neither rains nor snows there.
- **The hand** moves all of these. Click something with it, and a card lets you turn it around, nail
  it down, swap it, change its colour or take it away. A right click with any tool takes more of
  what is under the pointer.
- **Sky and all** is for everything else: the name, the size, the sky, light, weather, sounds and
  gravity.
- **Try it out** lets time go on, with you in it. **M** leads back to the tools.

**H** shows all keys. Everything is saved by itself, and Undo takes it back. Your places lie in a mod
of their own, which is called "My Places", and you can pass them on like any other mod.

The places of other mods have a pencil on their card. It lets you change them in the same way.

What you build is written down as text, in a drawing like the next one. You can change that by hand
as well, on the tab **Text** of the Workshop or with any editor.

### Drawn

A place can be drawn like an item, only that every letter is 32 pixels wide.

```mod
[place attic]
name = The Attic
about = Nobody has been up here for years.
walls = none
light = 55% amber
sound = Wind
echo = 25%
tile w = planks
tile c = thing crate
tile L = lamp 220 yellow flicker
tile b = decor bookcase
room = 32 32 896 256 boards brown 70%
|wwwwwwwwwwwwwwwwwwwwwwwwwwwwww|
|w............................w|
|w.............L..............w|
|w............................w|
|w............................w|
|w........wwwwwwww............w|
|w............................w|
|w......................c.....w|
|w..b.....@............cc.....w|
|wwwwwwwwwwwwwwwwwwwwwwwwwwwwww|
```

`tile` says what a letter stands for: a kind of ground, a liquid, `thing` and an item, `decor` and a
decoration, a `lamp`, or `start`, where one looks at first. These letters are taken already, but you
can give them another meaning:

<!-- list: letters of maps -->

`# rock`, `= planks`, `% soil`, `b brick`, `c concrete`, `m plate`, `i ice`, `s dune`, `t tiles`,
`~ water`, `! lava`, `@ start`

<!-- end of list -->

`smooth = yes` turns the corners of stairs into slopes, and `tile size = 16` makes everything finer.

### Written in numbers

Large places with hills are easier in numbers. They are counted in pixels from the upper left corner,
first to the right, then down.

```mod
[place long_hill]
name = The Long Hill
about = Made for soapbox racers.
size = 4096 2048
start = 500 900
sky = mesas
gravity = 80%
weather = dust 40% 30
ground = 0 1000, 900 1000, 2400 1600, 2900 1640, 3300 1500, 4096 1500 dune
block = 300 860 160 16 planks
shape = 3500 1500, 3760 1500, 3630 1410 rock
thing = tractor 700 1000
thing = pumpkin 380 860
decor = cactus 1200 1120
decor = tent 3400 1500
lamp = 3400 1420 220 orange night
```

The numbers of `thing` and `decor` are where the foot is. You can mix both ways: draw the ground, and
write down everything else.

### Furnish it in the game

What hangs together is easier to build than to describe: a swing, a trap, a lamp with its switch. Go
there and play. Build, pile up and tie together whatever you want, press **Esc**, and choose **Keep
as furniture**. From then on, all of that belongs to the place, down to the last rope.

## Pass it on

**Share** packs a mod into a single zip file and shows you where it is. Send it to somebody. They
only have to drop it on the window of the game, and it is there. A folder works in the same way.

- If your desktop runs on Wayland, as many on Linux do, the window doesn't notice what is dropped on
  it. Press **Folder** instead, put the file in there, and press **Read again**.
- The game also reads a folder called `mods` next to the program. That is useful for a stick.
- Count up the `version` before you pass on a newer one.
- Only put in pictures that you made or are allowed to share. The three mods that come with the game
  are free to use, change and share, like all the rest of it.
- Somebody who opens a saved world without the mod gets a note that things are missing.

## If something doesn't work

- **Mods** shows how many problems there are, and what they are about. Click one to go there. In the
  Workshop, lines with a problem are red, and tell you why when you point at them.
- A thing with a problem is often in the game all the same, only without that line.
- Is the mod switched on? The switch is in front of its name.
- Changed a file with another program? Click **Read again**.
- A thing falls apart at once: it is made of something that breaks easily, like glass or coal, and
  lands too hard.
- Nobody can hold it: it needs a `grip`.
- A rule happens only once: it waits for something that never stops. Try `every 1 second` with an
  `if`.
- A rule doesn't happen at all: put `say "Here"` in front, and look how far it gets.

## Everything there is

All these lists come from the program itself.

### Lines about the mod

<!-- list: lines of a mod -->

- `name = Banana Pack`: What the mod is called.
- `author = Somebody`: Who made it.
- `about = Bananas that do things.`: What is in it.
- `version = 1`: Count it up before you pass on a newer one.
- `website = example.org`: Where one finds out more.

<!-- end of list -->

### Lines for items

<!-- list: lines of items -->

**What it is**

- `name = Banana Phone`: What it is called on the shelf.
- `about = Ripe for a call.`: A sentence for the card that explains it.
- `shelf = things`: Where it is found: blades, guns, booms, machines, signals, potions, blocks,
  things, mods, or hidden.
- `like = pistol`: Everything about it comes from this item, unless you say otherwise.
- `replaces = duck`: It takes the place of this item of the game.

**Looks**

- `picture = phone.png`: A PNG file from the mod's folder. Or draw it with | bars |.
- `made of = metal`: What all of it is made of: wood, metal, stone, glass, rubber, cloth, ice,
  paper, powder, coal, straw, rind, pulp, vine core or solid iron.
- `tint = purple 60%`: Colours the whole picture. A number behind it says how strongly.
- `size = 200%`: Larger or smaller than the picture.
- `light = 150 yellow`: It shines: how far, and which colour. With "always" even when it is off.

**Behaves**

- `weight = 12`: In kilograms. Otherwise its pixels decide.
- `friction = 0.5`: 0 is ice, 1 is rubber.
- `bounce = 0.8`: 0 stays down, 1 comes all the way back.
- `unbreakable = yes`: yes or no.
- `hull = yes`: Keeps water out, so that it floats like a boat. yes or no.

**In the hand**

- `grip = 6 9 aimed`: Where a hand holds it. With "aimed" it points where folk look.
- `sharp = 1.5`: Cuts what it hits: 1 is a knife, 3 is an axe.
- `point = 30 2 right 20`: Stabs: where the tip is, which way it points and how deep it goes.

**Put together**

- `part = bell 10 4 rope 10 40`: Another item on it: which, where, and weld, hinge, wheel, rope or
  spring. Two more numbers say which of its own points goes there, or where the rope ends. "behind"
  puts it behind.
- `wheel = 20 30 big`: A wheel at this spot: small, wooden, big, huge or an item.
- `engine = yes`: Drives its wheels when it is used. yes or no.

**Shoots**

- `gun = throw duck`: Fires bullets, pellets, nails, bolts, rockets, flame, lightning, beam, frost,
  rail, harpoon, air, throw ITEM or liquid LIQUID.
- `wait = 0.2`: Seconds between two shots.
- `automatic = yes`: Goes on for as long as one holds it. yes or no.
- `shots = 3`: How many fly out at once.
- `burst = 3`: How many follow each other for one pull.
- `spread = 4`: How far they stray to either side, in degrees.
- `speed = 1200`: Of what flies out, in pixels a second. A pistol has 2900.
- `power = 400`: Of a gun: how much it goes through. A pistol has 170, a rifle 980. Of a bomb: how
  hard it hits, 330 for a pinecone.
- `push = 900`: How hard its shots push. A pistol has 520.
- `kick = 300`: How hard it kicks back. A pistol has 260.
- `sound = Pop`: What a shot sounds like.
- `muzzle = 24 3`: Where the shots come out.
- `cases = no`: Throws out empty shells. yes or no.

**Explodes**

- `bomb = fire`: It explodes: fire, cold, implode, sparkle, doom, blackout or splash LIQUID.
- `fuse = 3`: Seconds from using it to the bang.
- `reach = 200`: How far the bang reaches, in pixels. A pinecone has 135.
- `touchy = 300`: Goes off by itself when it bumps into something this fast. "no" for never.

**Has something in it**

- `holds = milk`: The liquid in it. Without anything else it is a thing that spills it when it
  breaks.
- `window = 4 6 10 12`: Where one sees that liquid: left, top, width, height.
- `potion = zest`: What a syringe is filled with.

**Remembers**

- `number lives = 3`: A number it remembers, with its name and what it starts with.

**For drawings**

- `colour a = red metal`: Which colour and material a letter of the drawing has. With "glow 50" at
  the end it shines.

<!-- end of list -->

### What a rule can wait for

<!-- list: events -->

- `when used`: Somebody uses it: F, a click with the hand tool, or a finger on the trigger.
- `when switched on`: It goes on, by hand or by a signal.
- `when switched off`: It goes off again.
- `when hit 200`: Something bumps into it at least this fast, in pixels a second. A fall from head
  height is about 200.
- `when shot`: A bullet, nail or pellet finds it.
- `when broken`: It breaks, bursts or gets blown up. The last thing it ever does.
- `when touched by folk`: Folk, ground, things, an item, a material or a liquid touches it.
- `when folk near 80`: One of those comes this close, in pixels. A pumpkin is 64 tall.
- `when picked up`: The hand tool or one of the folk takes it.
- `when dropped`: They let go of it again.
- `when burning`: It catches fire.
- `when hot 100`: It gets this hot, in degrees.
- `when cold 0`: It gets this cold.
- `when wet`: It gets wet.
- `when shocked`: Electricity runs through it.
- `when signal`: A signal arrives over a wire.
- `when spawned`: Right after it came into the world.
- `every 2 seconds`: Again and again.
- `always`: All the time. Amounts count per second here.

<!-- end of list -->

### What a rule can do

<!-- list: steps -->

- `say "Hello"`: A speech bubble. {name} stands for one of its numbers.
- `sound Bell`: Any sound of the game. Then how loud and how high, in percent.
- `explode 120`: It blows up: how far, how hard, and fire, cold, implode, sparkle, blackout or
  splash LIQUID.
- `blast 80`: The same, but it stays unharmed itself.
- `splash water 60`: Drops of a liquid fly out all around.
- `pour milk 40 ahead 200`: A jet of a liquid: drops, direction, speed.
- `spawn pebble 3 up 300`: Makes other things: how many, direction, speed. "lit" switches them on.
- `become duck`: It turns into something else.
- `push up 300`: Up, down, left, right, ahead, back, top, bottom, random, to folk, over folk, to
  mouse, away or here. Then who: me, them, near 100, folk 100.
- `attract 200 900`: Pulls everything within so many pixels. "repel" pushes it away.
- `hurt 30 them`: Percent of a limb's health. Who: them, near 100, folk 100.
- `heal 50 them`: Makes folk feel better.
- `give zest them`: Injects a potion.
- `burn`: Sets fire to it, or to them, near 100 and so on.
- `heat 50`: So many degrees hotter. "cool" does the opposite.
- `freeze them`: Turns them to ice for a while.
- `douse`: Puts out its fire.
- `wet them`: Makes them wet.
- `shock 1 them`: Electricity.
- `zap 120`: Lightning jumps to somebody or something within reach.
- `spin 2`: Turns a second. Below zero: the other way round.
- `brake 50%`: Slows it down. In a rule with "always" so much of its speed is gone after a second.
- `balance`: Turns it upright. In a rule with "always" it stays that way.
- `light 120 yellow 0.3`: A flash: how far, which colour, how many seconds.
- `smoke 6`: Also: sparks, flames, embers, bubbles, stars, steam, dust, chips, notes, drops. Then
  how many, and a colour.
- `shake 4`: Shakes the screen.
- `scare 200`: Folk within reach get a fright.
- `toggle`: Switches it. Also "switch on" and "switch off".
- `signal 0.5`: Sends a signal over its wires for so many seconds.
- `stick`: Glues it to whatever it touches.
- `weightless`: Takes its weight away. With "off" at the end it comes back, with "toggle" it
  switches.
- `ghost`: Nothing can touch it any more. Also with "off" or "toggle".
- `pin`: Holds it in place. Also with "off" or "toggle".
- `break`: Breaks it, or them.
- `crumble`: Turns it to dust.
- `vanish`: Gone without a trace.
- `set count 0`: Remembers a number under a name of its own.
- `add count 1`: Adds to such a number.
- `roll dice 1 6`: Any whole number from the first to the second.
- `wait 1`: The rest happens so many seconds later.
- `if held`: The rest happens only if this is so. "unless" for the opposite.

<!-- end of list -->

### What a rule can ask

These go behind `if` and `unless`.

<!-- list: conditions -->

- `if on`: It is switched on.
- `if held`: Somebody holds it.
- `if chance 30%`: Three times out of ten.
- `if folk near 80`: One of those is this close.
- `if touching ground`: Something like that touches it.
- `if burning`: It is on fire. Also: wet, frozen.
- `if hot 100`: At least this hot. Also: cold 0.
- `if fast 200`: At least this fast.
- `if upright`: Its top points up.
- `if night`: It is dark. Also: day.
- `if signal`: A signal arrives right now.
- `if count > 3`: One of its numbers. Also with < and =.

<!-- end of list -->

### What liquids and potions do

For `does`, `potion` and the step `give`.

<!-- list: potions -->

- `juice`: Folk are full of it, and soak it up when they run low.
- `water`: Wets things and puts out fires, and the light in a head.
- `fuel`: Burns, and so does whatever got some on it.
- `oil`: The same as fuel.
- `zest`: Wakes folk up, and lights a wick that went out.
- `acid`: Eats holes into things and folk.
- `frost`: Freezes.
- `cold`: The same as frost.
- `fizz`: Folk bubble for a while, and then they pop.
- `graft`: Closes wounds and lets rind grow back.
- `nap`: Sends folk to sleep.
- `sleep`: The same as nap.
- `milk`: Soothes sore folk, and helps against acid.
- `slime`: Slows down whatever is in it, and makes knees weak.
- `glue`: Whatever got some on it sticks to what it touches.
- `toxic`: Folk wilt in it, and plants go wild.
- `lava`: Melts, burns and sets things on fire.
- `cement`: Sticks to things. Injected, it makes folk stiff for a while.
- `nitro`: Explodes when it is hit, shot or heated. Injected, right away.
- `honey`: The same as slime.
- `mercury`: Does nothing from outside. Injected, it is as bad as toxic.
- `steel`: Makes folk as hard as steel for half a minute.
- `float`: Takes the weight off whatever gets enough of it.
- `nothing`: Only looks nice.

<!-- end of list -->

### Kinds of guns

Also `throw` and an item, or `liquid` and a liquid.

<!-- list: guns -->

- `bullets`: Fast and straight.
- `pellets`: Many small ones at once.
- `nails`: They stay where they hit, and fasten things.
- `bolts`: Slower, and they stick out.
- `rockets`: They explode where they arrive.
- `flame`: Sets fire to what is in front of it.
- `lightning`: Jumps to whatever is near.
- `beam`: Burns through things.
- `frost`: Freezes what is in front of it.
- `rail`: Goes through nearly everything.
- `harpoon`: On a rope that pulls.
- `air`: Blows things away.

<!-- end of list -->

### Kinds of bombs

Also `splash` and a liquid.

<!-- list: bombs -->

- `fire`: A usual explosion.
- `cold`: Freezes everything around it.
- `implode`: Pulls everything in.
- `sparkle`: Fireworks.
- `doom`: Far too much of everything.
- `blackout`: Nothing breaks, but all machines stop.

<!-- end of list -->

### Wheels

Any item can be a wheel, but these are round.

<!-- list: wheels -->

- `small`: For carts.
- `wooden`: With spokes.
- `big`: For trucks.
- `huge`: For tractors.

<!-- end of list -->

### Shelves

<!-- list: shelves -->

- `blades`: Sharp things, blunt things, and drills.
- `guns`: Whatever fires something.
- `booms`: Whatever goes off.
- `machines`: Motors, saws, pumps and so on.
- `signals`: Buttons, wires and lamps.
- `potions`: Syringes and cans.
- `blocks`: To build with.
- `things`: Everything else.
- `seeds`: Whatever grows.
- `mods`: A shelf only for things from mods.
- `hidden`: Not on any shelf. For parts of other things, and for what they throw.

<!-- end of list -->

### Materials

<!-- list: materials -->

- `wood`: 22 kg for 1,000 pixels. Breaks under hard blows. Burns from 300 degrees on.
- `metal`: 85 kg for 1,000 pixels. Never breaks from a blow. Lets electricity through. Also `steel`,
  `iron`.
- `solid iron`: 170 kg for 1,000 pixels. Never breaks from a blow. Lets electricity through. Also
  `lead`, `heavy`.
- `stone`: 75 kg for 1,000 pixels. Breaks under hard blows. Also `rock`, `brick`, `concrete`.
- `glass`: 55 kg for 1,000 pixels. Shatters easily.
- `rubber`: 30 kg for 1,000 pixels. Never breaks from a blow. Bounces. Burns from 420 degrees on.
  Also `plastic`.
- `cloth`: 12 kg for 1,000 pixels. Never breaks from a blow. Burns from 240 degrees on. Also
  `fabric`, `wool`, `leather`.
- `ice`: 28 kg for 1,000 pixels. Breaks easily. Slippery.
- `paper`: 8 kg for 1,000 pixels. Breaks easily. Burns from 200 degrees on. Also `cardboard`.
- `powder`: 40 kg for 1,000 pixels. Never breaks from a blow. Burns from 170 degrees on. Also
  `gunpowder`.
- `coal`: 14 kg for 1,000 pixels. Shatters easily. Also `char`.
- `straw`: 12 kg for 1,000 pixels. Breaks easily. Burns from 190 degrees on. Also `hay`.
- `rind`: 36 kg for 1,000 pixels. Breaks easily. Lets electricity through. Burns from 330 degrees
  on. Also `peel`.
- `pulp`: 36 kg for 1,000 pixels. Breaks easily. Lets electricity through. Burns from 360 degrees
  on. Also `flesh`.
- `vine core`: 45 kg for 1,000 pixels. Breaks easily. Lets electricity through. Burns from 400
  degrees on. Also `core`.

<!-- end of list -->

### Colours

All of them also with `dark` or `light` in front. Every material is the name of a colour as well.

<!-- list: colours -->

`black`, `white`, `grey`, `gray`, `silver`, `charcoal`, `slate`, `red`, `crimson`, `maroon`, `ruby`,
`coral`, `peach`, `rust`, `orange`, `amber`, `yellow`, `lemon`, `gold`, `brass`, `bronze`, `copper`,
`lime`, `green`, `grass`, `leaf`, `olive`, `mint`, `emerald`, `teal`, `cyan`, `turquoise`, `sky`,
`blue`, `navy`, `indigo`, `water`, `purple`, `violet`, `plum`, `lilac`, `lavender`, `magenta`,
`pink`, `rose`, `skin`, `brown`, `tan`, `beige`, `khaki`, `cream`, `sand`, `lava`, `ink`

<!-- end of list -->

### Sounds

<!-- list: sounds -->

- **Once:** `Wood`, `Metal`, `Stone`, `Glass`, `Rubber`, `Soft`, `Rind`, `Heavy`, `Ice`, `Paper`,
  `WoodBreak`, `StoneBreak`, `GlassBreak`, `IceBreak`, `Crunch`, `Snap`, `Squish`, `Splat`,
  `Squirt`, `Drip`, `Splash`, `Stab`, `Slice`, `Pistol`, `Revolver`, `Smg`, `Shotgun`, `Rifle`,
  `Harvester`, `Thresher`, `Nail`, `Bow`, `Cob`, `Arc`, `Beam`, `Click`, `Ricochet`, `Casing`,
  `Boom`, `BigBoom`, `Doom`, `Implode`, `Freeze`, `Pop`, `Whistle`, `Ouch`, `Yell`, `Sigh`, `Hum`,
  `Button`, `Relay`, `Boing`, `Bell`, `Squeak`, `Beep`, `Zap`, `Inject`, `Ignite`, `Quench`,
  `Sizzle`, `Clunk`, `Connect`, `Hover`, `Tap`, `Open`, `Close`, `Spawn`, `Erase`, `Pin`, `Nope`,
  `Undo`, `Save`, `Slow`, `Fast`, `Musket`, `Rail`, `Charge`, `Sling`, `Puff`, `Cannon`, `Warp`,
  `Piano`, `Chime`, `Dark`, `Gurgle`
- **On and on:** `Fire`, `Motor`, `Saw`, `Chainsaw`, `Thrust`, `Air`, `Buzz`, `Belt`, `Siren`,
  `Fuse`, `Flame`, `Ray`, `Frost`, `Blend`, `Scrape`, `Pour`, `Dusk`, `Cave`, `Wind`, `Birds`,
  `Room`, `Space`, `Under`, `Hiss`, `Chop`, `Grind`, `City`, `Furnace`, `Sea`

<!-- end of list -->

### Lines for liquids

<!-- list: lines of liquids -->

**What it is**

- `name = Banana Milk`: What it is called on the shelf.
- `about = Shaken, not stirred.`: A sentence for the card that explains it.
- `like = milk`: Everything about it comes from this liquid, unless you say otherwise.
- `replaces = milk`: It takes the place of this liquid of the game.

**Looks**

- `colour = #f6e27a`: Its colour.
- `see-through = 40%`: How clear it is. Water has 62%, milk 5%.
- `glow = 50%`: How much it shines by itself.

**Flows**

- `thick = 30%`: How slowly it runs: water has 8%, honey 86%.
- `weight = 1.2`: Water has 1. Lighter things swim on heavier ones.
- `sticky = yes`: Things that got some on them stick to each other. yes or no.
- `wobbly = 30%`: Holds together like jelly.
- `bounce = 20%`: How bouncy it is. Slime has some.

**Does**

- `does = zest`: What it does to things: water, juice, milk, fuel, acid, frost, zest, fizz, graft,
  nap, slime, glue, toxic, lava, nitro, honey, steel, float or nothing.
- `heat = 80`: How warm it is when it is poured, in degrees.
- `dries = 20`: Seconds until a lone drop is gone.

**Turns solid**

- `hardens after = 8`: Turns solid so many seconds after it was poured.
- `hardens below = 0`: Turns solid when it gets colder than this.
- `into = icelump`: The item it turns into. It lends its colours and its material.

<!-- end of list -->

### Lines for folk

<!-- list: lines of folk -->

**Who they are**

- `name = Banana`: What they are called on the shelf.
- `about = Slips on itself.`: A sentence for the card that explains them.
- `like = cuke`: Everything about them comes from these folk, unless you say otherwise.
- `alive = yes`: no makes a dummy of them. yes or no.

**Looks**

- `skin = yellow`: The colour of head and body.
- `limbs = brown`: The colour of arms and legs.
- `inside = cream`: The colour of the pulp.
- `juice = #fff07a`: The colour of the juice.
- `pattern = smooth`: What the skin looks like: ribs, stripes, bumps, smooth, fibre, shell or
  stitched.
- `face = 3`: Which face they have, from 1 to 5.
- `wide = 90%`: How wide they are.
- `tall = 110%`: How long their arms and legs are.
- `picture = banana.png`: A PNG file with all their parts, painted over the template from the
  Workshop.

**Can take**

- `tough = 150%`: How much they can take.
- `juicy = 100%`: How much juice they hold.
- `leaks = 80%`: How fast they lose it.
- `weight = 90%`: How heavy they are.
- `friction = 0.2`: 0 is ice, 1 is rubber.
- `burns = 100%`: How easily they catch fire.
- `voice = 140%`: How high their voice is.

<!-- end of list -->

### Patterns for folk

<!-- list: patterns -->

- `ribs`: Like a pumpkin.
- `stripes`: Like a melon.
- `bumps`: Like a cucumber.
- `smooth`: Like a butternut.
- `fibre`: Like a luffa.
- `shell`: Like a calabash.
- `stitched`: Like a dummy.

<!-- end of list -->

### Lines for places

<!-- list: lines of places -->

**What it is**

- `name = Banana Island`: What it is called on its postcard.
- `about = Mind the peel.`: A sentence for the postcard.

**World**

- `size = 4096 2048`: How wide and how high it is, in pixels. A pumpkin is 64 tall. Drawn maps know
  their size by themselves.
- `start = 2000 1500`: Where one is looking at first.
- `sky = sea`: What one sees in the distance: patch, shed, cellar, quarry, pond, moon, city, works,
  bunker, cavern, farmland, mesas, summits, sea, fairground, haunted, kingdom, jungle, volcano,
  orbit, reef, skyline or kitchen.
- `horizon = 1500`: How far from the top the sky meets the land.
- `light = 80% light blue`: How bright it is, and in which colour.
- `weather = snow 40% 20`: snow, rain, leaves, dust, fireflies or embers, how much of it, and how
  strong the wind is.
- `sound = Birds`: What one hears all the time: Wind, Birds, Cave, Room, City, Sea and so on.
- `echo = 30%`: How much it echoes.
- `temperature = 20`: In degrees. Water freezes below -4.
- `clear water = 250%`: How far one can see under water. 100% is a pond, 300% is a tropical sea.
- `gravity = 100%`: The moon has 17%.

**Ground**

- `walls = rock`: What closes it off at both ends, or none.
- `ground = 0 1500, 900 1450, 2000 1500 soil`: Solid ground: its corners from left to right, and
  what it is made of. All below is filled.
- `block = 300 1200 200 32 planks`: A box: left, top, width, height, and what it is made of.
- `shape = 300 900, 500 900, 400 700 rock`: A shape without dents: up to 8 corners, and what it is
  made of.
- `pool = 900 1520 400 200 water`: Deep liquid: left, top, width, height, and which.
- `smooth = yes`: Turns the corners of stairs into slopes. yes or no.
- `tile size = 32`: How many pixels a letter of the map is wide.

**Furniture**

- `thing = crate 700 1500`: An item that stands there: which, where its foot is, and left or fixed.
- `decor = tree 700 1500`: A decoration behind everything: which, and where its foot is. With
  "front" before everything.
- `picture = statue.png 800 1500`: A picture from the mod's folder: which file, and where its foot
  is. With "front" before everything.
- `lamp = 400 1100 250 yellow flicker`: Light: where, how far, which colour, and steady, flicker,
  blink, pulse, faulty or night.
- `room = 300 1200 400 200 bricks brown 60%`: A painted wall in the back: left, top, width, height,
  pattern and colour. Then how bright it is in there.
- `furniture = home.sqsh`: A file with everything that stands around, made with "Keep as furniture"
  in the Workshop.

**In the air**

- `steam = 900 1500 6 80 white`: Also smoke, sparks, drips, bubbles, flame and waterfall: where, how
  large, how far it goes, and a colour.

**For drawings**

- `tile x = brick`: What a letter of the drawn map stands for: a kind of ground, a liquid, start,
  thing KEY, decor NAME or lamp 200 yellow flicker.

<!-- end of list -->

### Skies

<!-- list: skies -->

`patch`, `shed`, `cellar`, `quarry`, `pond`, `moon`, `city`, `works`, `bunker`, `cavern`,
`farmland`, `mesas`, `summits`, `sea`, `fairground`, `haunted`, `kingdom`, `jungle`, `volcano`,
`orbit`, `reef`, `skyline`, `kitchen`

<!-- end of list -->

### Kinds of ground

<!-- list: grounds -->

`soil`, `rock`, `brick`, `planks`, `tiles`, `moon`, `asphalt`, `concrete`, `plate`, `snow`, `sand`,
`cobble`, `shingle`, `ice`, `crystal`, `basalt`, `plaster`, `hull`, `boxred`, `boxblue`,
`boxyellow`, `autumn`, `swamp`, `dune`, `strange`, `ashlar`, `ruin`, `jungle`, `reef`, `panel`,
`marble`, `carpet`, `ember`, `cheese`

<!-- end of list -->

### Patterns for rooms

<!-- list: walls -->

`bricks`, `boards`, `planks`, `paper`, `dots`, `flowers`, `diamonds`, `tiles`, `plaster`, `plates`,
`wavy`, `rough`, `stones`, `glyphs`, `panels`, `plain`

<!-- end of list -->

### Weather

<!-- list: weather -->

- `snow`: Flakes, inside too if there is no roof.
- `rain`: Makes everything wet to look at.
- `leaves`: Blown along by the wind.
- `dust`: Little motes that hang in the light.
- `fireflies`: For warm evenings.
- `embers`: For places with a lot of fire.
- `none`: Clear skies.

<!-- end of list -->

### Decorations

<!-- list: decorations -->

`tree`, `autumn tree`, `blossom tree`, `dead tree`, `pine`, `snowy pine`, `bush`, `autumn bush`,
`grass`, `flowers`, `reeds`, `fern`, `cactus`, `vine`, `mushroom`, `glowing mushroom`, `rock`,
`crystals`, `purple crystals`, `stalagmite`, `stalactite`, `icicles`, `fence`, `pickets`,
`scarecrow`, `well`, `silo`, `sacks`, `haystack`, `weather vane`, `buoy`, `lifebuoy`, `anchor`,
`net`, `gull`, `lighthouse`, `bridge`, `mine`, `snowman`, `skis`, `big wheel`, `tent`,
`market stall`, `balloons`, `carousel`, `tool wall`, `preserves`, `jack`, `curtain`, `bunting`,
`tyre swing`, `target`, `camera`, `barrel rack`, `digger`, `hut`, `heap`, `floodlight`, `lilies`,
`chest`, `lander`, `dome`, `solar panel`, `dish`, `flag`, `wreck`, `saucer`, `window`, `lit window`,
`dark window`, `door`, `shop`, `awning`, `street lamp`, `hydrant`, `bench`, `bin`, `dumpster`,
`poster`, `aircon`, `roof tank`, `antenna`, `parked car`, `stairs`, `painting`, `shelf`, `bookcase`,
`cupboards`, `counter`, `stove`, `bed`, `wardrobe`, `clock`, `standing clock`, `hanging lamp`,
`fireplace`, `radiator`, `sink`, `toilet`, `pot plant`, `television`, `cobweb`, `vessel`, `console`,
`fan`, `gear`, `truss`, `furnace`, `warning sign`, `locker`, `specimen`, `screen`, `computer`,
`lab table`, `whiteboard`, `robot arm`, `pipe`, `standing pipe`, `outlet`, `railing`, `rungs`,
`brazier`, `rat`, `stock`, `tombstone`, `crypt`, `iron fence`, `iron gate`, `coffin`, `ghost`,
`bat`, `candles`, `chandelier`, `portrait`, `organ`, `cauldron`, `armour`, `stained glass`,
`archway`, `banner`, `throne`, `portcullis`, `weapon rack`, `shield`, `feast`, `cell`, `gibbet`,
`pillory`, `wall torch`, `campfire`, `trebuchet`, `palm`, `thicket`, `parrot`, `stone head`,
`totem`, `idol`, `spikes`, `leaf hut`, `vent`, `drill`, `helicopter`, `seismograph`, `porthole`,
`wide window`, `airlock`, `space suit`, `sleep pod`, `hydroponics`, `solar wing`, `nozzle`,
`rocket`, `satellite`, `ring station`, `asteroid`, `coral`, `brain coral`, `sea fan`, `anemone`,
`kelp`, `starfish`, `clam`, `jellyfish`, `shark`, `whale bones`, `amphora`, `submarine`, `desk`,
`water cooler`, `copier`, `lift`, `portable loo`, `pallet`, `window lift`, `blimp`, `cat`,
`mouse hole`, `flower pot`, `big clock`, `cookbook`, `utensils`, `knife`, `pan`, `kettle`,
`soup pot`, `toaster`, `mug`, `cereal`, `milk carton`, `loaf`, `butter`, `egg`, `cream cake`,
`wine bottle`, `spice jar`

<!-- end of list -->

### Items of the game

For `like`, `replaces`, `part`, `thing`, and wherever a rule needs an item.

<!-- list: items -->

- **Blades & bats:** `knife` (Carving Knife), `machete`, `sickle`, `scythe`, `hatchet`, `pitchfork`,
  `stake` (Bean Stake), `rake`, `shovel`, `mallet`, `sledge` (Sledgehammer), `bat`, `pan` (Frying
  Pan), `chainsaw`, `cleaver`, `sabre`, `spear`, `battleaxe` (Battle Axe), `pickaxe`, `crowbar`,
  `wrench`, `rollingpin` (Rolling Pin), `spikebat` (Spiked Bat), `flail`, `star` (Throwing Star),
  `boomerang`, `drill` (Power Drill), `zapstick` (Zap Stick), `brand` (Branding Iron)
- **Guns:** `pistol`, `revolver`, `smg` (Pea Shooter), `shotgun` (Double Barrel), `rifle` (Crow
  Rifle), `harvester`, `thresher`, `nailer` (Nail Gun), `crossbow`, `burner` (Weed Burner), `cob`
  (Cob Launcher), `eel` (Eel Gun), `sunbeam`, `frostbiter`, `pocket` (Pocket Pistol), `handcannon`
  (Hand Cannon), `autopistol` (Auto Pistol), `chopper` (Bean Chopper), `burst` (Three-Pea Rifle),
  `musket`, `sawnoff` (Sawn-Off), `combine`, `bigcrow` (Big Crow), `railgun` (Rail Gun),
  `slingshot`, `popper` (Popcorn Gun), `pinelauncher` (Pinecone Launcher), `flaregun` (Flare Gun),
  `harpoon` (Harpoon Gun), `soaker`, `aircannon` (Air Cannon), `cannon` (Field Cannon), `turret`
- **Booms:** `pinecone`, `dynamite`, `keg` (Powder Keg), `drum` (Fuel Drum), `mine` (Garden Mine),
  `putty` (Blast Putty), `firework`, `coldsnap` (Cold Snap), `imploder`, `turnip` (Prize Turnip),
  `nitrobottle` (Nitro Bottle), `firebottle` (Fire Bottle), `pomegranate`, `sticky` (Burr Bomb),
  `gasbottle` (Gas Bottle), `smokepot` (Smoke Pot), `blackout`, `lavabomb` (Lava Bomb), `gluebomb`
  (Glue Bomb)
- **Machines:** `motor` (Motor Wheel), `piston`, `conveyor`, `blower`, `thruster`, `saw` (Buzz Saw),
  `magnet`, `springpad` (Spring Pad), `hotplate` (Hot Plate), `coldplate` (Cold Plate), `press`
  (Juice Press), `blender`, `gyro`, `balloon`, `tap`, `pump`, `drain`, `sprinkler`, `mixer` (Cement
  Mixer), `servo` (Servo Arm), `winch`, `rotor`, `hoverpad` (Hover Pad), `levitator`, `vacuum`,
  `heatlamp` (Heat Lamp), `teleporter`, `shredder`
- **Signals:** `battery`, `button`, `lever`, `plate` (Pressure Plate), `eye` (Tripwire Eye),
  `ticker`, `gate_not` (NOT Gate), `gate_and` (AND Gate), `latch`, `gate_or` (OR Gate), `gate_xor`
  (XOR Gate), `delay`, `pulse`, `radio`, `keys` (Key Switch), `heateye` (Heat Eye), `float` (Float
  Switch), `dynamo`, `chime`, `bulb` (Light Bulb), `lantern`, `siren`, `coil` (Zap Coil)
- **Potions:** `shot_juice` (Juice Syringe), `shot_zest` (Zest Syringe), `shot_graft` (Graft
  Syringe), `shot_nap` (Nap Syringe), `shot_acid` (Acid Syringe), `shot_frost` (Frost Syringe),
  `shot_fizz` (Fizz Syringe), `shot_steel` (Steel Syringe), `shot_float` (Float Syringe), `jar`,
  `wateringcan` (Watering Can), `fuelcan` (Fuel Can), `waterbomb` (Water Balloon), `torch`,
  `lighter`, `bandage`
- **Seeds:** `seed_pumpkin` (Pumpkin Seed), `seed_butternut` (Butternut Seed), `seed_melon` (Melon
  Seed), `seed_cuke` (Cucumber Seed), `seed_luffa` (Luffa Seed), `seed_calabash` (Calabash Seed),
  `seed_sunflower` (Sunflower Seed), `seed_bean` (Odd Bean), `seed_oak` (Acorn), `seed_cactus`
  (Cactus Seed), `seed_snapper` (Snapper Seed), `seed_boom` (Boom Seed), `seed_glow` (Glowcap Spore)
- **Blocks:** `crate`, `smallcrate` (Small Crate), `plank`, `beam` (Wooden Beam), `post`, `log`,
  `brick`, `cinder` (Cinder Block), `slab` (Concrete Slab), `sheet` (Metal Sheet), `girder`, `pane`
  (Glass Pane), `ice` (Ice Block), `hay` (Hay Bale), `sandbag`, `mattress`, `barrel`, `box`
  (Cardboard Box), `anvil`, `boulder`, `wedge` (Ramp), `stairs`, `hatch` (Sliding Door), `window`,
  `ladder`, `scaffold` (Scaffolding), `fence`, `brickwall` (Brick Wall), `column`, `arch` (Stone
  Arch), `roof`, `armour` (Armour Plate), `glassblock` (Glass Block), `tank` (Glass Tank), `vat`
  (Steel Vat), `pipe`, `funnel`, `ring` (Concrete Ring), `bridge` (Rope Bridge), `chain`
- **Things:** `truck` (Pickup Truck), `cart` (Hand Cart), `deck` (Skateboard), `wheel_big` (Truck
  Wheel), `wheel_wood` (Cart Wheel), `tyre` (Old Tyre), `ball` (Rubber Ball), `bowling` (Bowling
  Ball), `bucket`, `chair`, `table`, `cone` (Traffic Cone), `horn` (Gramophone), `bell`, `duck`
  (Rubber Duck), `tractor`, `boat` (Rowing Boat), `umbrella`, `piano`, `sofa`, `bathtub`, `fridge`,
  `safe`, `streetlamp` (Street Lamp), `domino`, `cannonball`, `wrecker` (Wrecking Ball)
- **Not on any shelf:** `piston_head`, `press_plate`, `blender_blade`, `wheel_small` (Small Wheel),
  `bolt`, `cement` (Hard Cement), `basalt` (Cold Lava), `icelump` (Lump of Ice), `cobshell`
  (Exploding Cob), `flail_ball` (Spiked Ball), `pebble`, `popcorn`, `flareshell` (Flare),
  `harpoon_bolt` (Harpoon), `pomseed` (Pomegranate Seed), `turret_head` (Turret Gun), `servo_arm`,
  `hatch_panel` (Door Panel), `pipe_low` (Pipe), `wheel_huge` (Tractor Wheel)

<!-- end of list -->

### Liquids of the game

<!-- list: liquids -->

`water`, `milk`, `juice`, `slime`, `glue`, `toxic` (Toxic Waste), `lava`, `cement`, `nitro`
(Nitroglycerine), `oil` (Lamp Oil), `acid`, `honey`, `mercury` (Quicksilver), `chill` (Liquid Cold)

<!-- end of list -->

### Folk of the game

<!-- list: folk -->

`pumpkin`, `butternut`, `melon`, `cuke` (Cucumber), `luffa`, `calabash`, `dummy` (Straw Dummy)

<!-- end of list -->
