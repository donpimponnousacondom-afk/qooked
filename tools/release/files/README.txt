Qooked @VERSION@ for Linux
https://github.com/donpimponnousacondom-afk/qooked

Quake (1996), ported to the programming language Blood, with ray traced light and a chainsaw.


Start

      ./qooked

  ./qooked --help lists the options. There is nothing to install.

  Solo, New Game is Quake as it was. Solo, ULTRAQOOKED, the red line, is a mode of its own: half as fast again, with a wide view and
  electro and techno. Hold Space there, and you hop on and on, faster with every hop.


Keys

  W A S D and mouse   walk and look around        Escape             menu
  left mouse button   shoot                       F1                 manual, with your keys
  Space               jump                        key left of 1      console
  1 to 8              weapons                     Alt+Enter          window or whole screen
  chainsaw            key 1, again for the axe    F12                picture

  The guide for players:  https://github.com/donpimponnousacondom-afk/qooked/blob/v@VERSION@/docs/playing.md


Game data

@DATA@


What you need

  - a 64-bit PC with Linux and glibc 2.31 or newer: Debian 11, Ubuntu 20.04, Fedora 32 or anything later
  - a graphics card that knows Vulkan 1.3, with a driver from 2023 or later. Ray traced light needs "ray queries" as well, which
    NVIDIA RTX, AMD Radeon RX 6000, Intel Arc and newer cards have. Without them the game takes Quake's own light maps.

  This is the version for Linux. For Windows 11 there are trial versions at the address above, under Releases.


Your files

  Everything that Qooked writes lies in the folder "player" here: settings, saved games, pictures and demos in player/id1, for a mod in
  a folder of its own beside that, and the log in player/qooked.log. It writes nowhere else on your computer. To remove Qooked, delete
  this folder.

  So keep this folder where you may write: in your home folder for example, not in /opt.

  A newer version: move the folder "player" from the old one into the new one.

  Versions up to 0.3.0-alpha.10 kept your files in ~/.local/share/qooked. At the first start this one copies settings, saved games,
  demos and pictures from there and tells you so in the console. ./remove-old-files.sh then deletes the old folder, and the entry in the
  menu of your desktop if you had one. It shows what is there and asks first.


Licences

  Qooked is free software under the GNU General Public License, version 2 or later, see LICENSE. It comes from the source code of
  Quake, copyright (C) 1996-1997 Id Software, Inc., and of QuakeSpasm. The source of this version is at the address above, under
  the tag v@VERSION@. That includes the QuakeC of assets/qooked/progs.dat, in the folder qc.

  CREDITS.md and assets/qooked/CREDITS say where the pictures, sounds and shaders come from. The folder licenses holds the terms of
  SDL 3 (zlib licence, with parts by others) and of Blood's standard library (MIT, with parts by others), which are both inside the
  program.

  LibreQuake is BSD-3-Clause, its game code progs.dat and pop.lmp are GPL-2.0-or-later. Its licences and credits are in id1/docs, its
  source is at https://github.com/lavenderdotpet/LibreQuake under the tag v0.09-beta.
