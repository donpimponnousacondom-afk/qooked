Qooked @VERSION@ for Windows 11
https://github.com/donpimponnousacondom-afk/qooked

Quake (1996), ported to the programming language Blood, with ray traced light and a chainsaw.

THIS IS AN ALPHA, made for testing. Expect faults.


What you need

  - Windows 11, 64 bit
  - a processor with AVX2
  - a graphics card with a current driver that knows Vulkan 1.3. Ray traced light needs an NVIDIA RTX, AMD Radeon RX 6000,
    Intel Arc or something newer. Other cards play with the original light maps.


Start

  Unpack the whole zip into a folder of your own, for example on the desktop, but not in "Program Files": the game writes into its own
  folder. Leave everything in there together and double click qooked.exe.

  Windows will warn you, because the program is not signed: click "More info", then "Run anyway".

  The first start takes longer, because the graphics driver translates the shaders.

  Solo, New Game is Quake as it was. Solo, ULTRAQOOKED, the red line, is a mode of its own: half as fast again, with a wide
  view and electro and techno. Hold Space there, and you hop on and on, faster with every hop.


Keys

  W A S D and mouse   walk and look around        Escape             menu
  left mouse button   shoot                       F1                 manual, with your keys
  Space               jump                        key left of 1      console
  1 to 8              weapons                     Alt+Enter          window or whole screen
  chainsaw            key 1, again for the axe    F12                picture

  Picture quality is in the menu under Options, Graphics, Quality. "Auto" finds out in the first seconds of play what
  your card can do.

  This version has new, finer skins for your weapons and the dog. To see the old ones, open the console and type
  r_newtextures 0 (1 brings the new ones back).

  The guide for players:  https://github.com/donpimponnousacondom-afk/qooked/blob/v@VERSION@/docs/playing.md


Playing together

  One of you starts the game:  Online, Start Game. The row "Mode" there chooses between the normal game and ULTRAQOOKED.
  The first time, the firewall of Windows asks whether networks may reach qooked. Click "Allow", or nobody gets in from
  another computer. After "Cancel" it does not ask again: open Windows Security, Firewall & network protection, "Allow an
  app through firewall", and tick qooked.

  The others in your network:  Online, Join Game, "Search for local games...". They are not asked anything. If the search
  finds nothing, they type your address under "Join game at:". Your page Start Game shows it.

  Friends elsewhere need the address that your house has on the Internet, not the one on that page. Before they
  join, send UDP port 26000 on to the computer with the game, in the menu of your router; most call that "port
  forwarding". We have not tried that yet.

  A server that shows no picture and needs no player: put this line into a file server.bat in this folder and double click it.

    start qooked.exe -dedicated 8 +ultraqooked 1 +map lqdm1

  Its window takes commands: status, say hello, changelevel lqdm2, kick NAME. With quit, with the X of the window, or when you
  sign out of Windows it says goodbye to the players and ends.


How fast is your card?

  Update the graphics driver, double click measure.bat and wait about five minutes with the window in front: the game plays a
  demo at all five levels of quality. Then send us the folder that it opens. It holds a report, pictures and the log.
  In a terminal options may follow, for example  measure.bat -width 1920 -height 1080


Your files

  Everything that Qooked writes lies in the folder  player  here:

    qooked.log            what the program said at the last start, with the name of your graphics card
    qooked.previous.log   the same for the start before
    server.log            what the last server without a picture said; a second one at the same time has server-2.log
    id1                   settings (config.cfg), saved games, pictures and demos

  It writes nowhere else on your computer. To remove Qooked, delete this folder. Two things come from Windows and not from Qooked: the
  driver of your graphics card keeps translated shaders in a store of its own, as for every game, and if you allowed Qooked in the
  firewall, that entry stays there.

  A newer version: move the folder  player  from the old one into the new one.

  Versions up to 0.3.0 alpha 10 kept your files in %APPDATA%\qooked. At the first start this one copies settings, saved games, demos and
  pictures from there and tells you so in the console. After that  remove-old-files.bat  deletes the old folder. It shows what is there and
  asks first.


Something is wrong?

  Please report it at https://github.com/donpimponnousacondom-afk/qooked/issues with the file player\qooked.log, or player\server.log if
  it was a server, and the name of your graphics card. If the game crashed, copy the log before you start it again twice.

  To start in a window:        qooked.exe -window
  To choose another card:      qooked.exe -gpu 2

  "The graphics card stopped answering": the driver of the card gave up, and Qooked could not go on. If you played alone, your
  game is saved: the last line of the page Load is called "rescue". Update the driver, or choose a lower quality under Options,
  Graphics. Please send us the log. If it happens again and again, start once with  qooked.exe -trail  and send that log:
  it says which command the card was busy with.


What was checked

  This version was compiled for Windows on a computer with Linux and started there with Wine, which stands in for Windows, and
  with a software driver for Vulkan, which draws on the processor: the title and its demos, a map, ULTRAQOOKED from the menu,
  screenshots, a saved game, settings kept for the next start, the messages when something is missing, and the first level of
  measure.bat in a small window. Two programs played together, in a game from the menu and on a server.
  Wine is not Windows: how windows behave there, the firewall and real drivers do not show in it. Nobody listened to the sound.
  We did not start this version on a real graphics card under Windows ourselves, and nobody has played between two real
  computers with Windows yet, or over the Internet.


Licences

  Qooked is free software under the GNU General Public License, version 2 or later, see LICENSE.txt. It comes from the source
  code of Quake, copyright (C) 1996-1997 Id Software, Inc., and of QuakeSpasm. The source of this version is at the address
  above, under the tag v@VERSION@. That includes the QuakeC of assets/qooked/progs.dat, in the folder qc.

  assets/qooked/CREDITS says where the files there come from. The folder licenses holds the terms of SDL 3 (zlib licence, with
  parts by others), which is SDL3.dll, and of Blood's standard library (MIT, with parts by others) and the runtime of mingw-w64,
  which are in qooked.exe.
  The photographed skies (menu: Graphics, Sky) are from Poly Haven, licence CC0; licenses/Qooked-credits.md names the people.

  The game data in id1 is LibreQuake v0.09-beta: BSD-3-Clause, its game code progs.dat and pop.lmp are GPL-2.0-or-later. Its
  licences and credits are in id1/docs, its source is at https://github.com/lavenderdotpet/LibreQuake under the tag v0.09-beta.
