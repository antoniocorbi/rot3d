# URL is the latest "nixos-unstable" at the time I'm writing this.
# The rustc in the 22.11 channel is too old for egui.
# { pkgs ? import (builtins.fetchTarball "https://github.com/NixOS/nixpkgs/archive/68196a61c26748d3e53a6803de3d2f8c69f27831.tar.gz") { }
# , lib ? pkgs.lib
# }:

{ pkgs ? import <nixpkgs> {}, lib ? pkgs.lib }:
# Adapted from https://scvalex.net/posts/63/
let
  libPath = lib.makeLibraryPath (with pkgs; [
    libGL
    libxkbcommon
    wayland
    xorg.libX11
    xorg.libXcursor
    xorg.libXi
    xorg.libXrandr
  ]);
in
pkgs.mkShell {
  #buildInputs = with pkgs; [ cargo rustc ];
  LD_LIBRARY_PATH = libPath;
}
