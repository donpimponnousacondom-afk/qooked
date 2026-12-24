Qooked @VERSION@ for Linux
https://github.com/donpimponnousacondom-afk/qooked

Quake (1996), ported to the programming language Blood, with ray traced light and a chainsaw.


Start

      ./qooked

  ./qooked --help lists the options. ./add-to-menu.sh puts Qooked into the menu of your desktop, and with --remove takes it out.


Game data

@DATA@

  If you own Quake, Qooked finds the one of Steam by itself. For any other copy name the folder that holds id1:

      ./qooked -basedir FOLDER


What you need

  - a 64-bit PC with Linux and glibc 2.31 or newer: Debian 11, Ubuntu 20.04, Fedora 32 or anything later
  - a graphics card whose driver knows Vulkan 1.3. Ray traced light needs "ray queries" as well, which NVIDIA RTX, AMD Radeon
    RX 6000, Intel Arc and newer cards have. Without them the game takes Quake's own light maps.

  There is no version for Windows yet. It is planned.


Your files

  Settings, saved games and pictures are in ~/.local/share/qooked. To remove Qooked, delete that folder and this one.


Licences

  Qooked is free software under the GNU General Public License, version 2 or later, see LICENSE. It comes from the source code of
  Quake, copyright (C) 1996-1997 Id Software, Inc., and of QuakeSpasm. The source of this version is at the address above, under
  the tag v@VERSION@. That includes the QuakeC of assets/qooked/progs.dat, in the folder qc.

  assets/qooked/CREDITS says where the files there come from. The folder licenses holds the terms of what is inside the program:
  SDL 3 (zlib licence, with parts by others), Blood's standard library (MIT, with parts by others) and the sharpening filter of
  AMD's FSR 1 (MIT).

  LibreQuake is BSD-3-Clause, its game code progs.dat and pop.lmp are GPL-2.0-or-later. Its licences and credits are in id1/docs, its
  source is at https://github.com/lavenderdotpet/LibreQuake under the tag v0.09-beta.
