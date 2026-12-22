{
  pkgs ? import <nixpkgs> { },
}:
pkgs.mkShell {
  nativeBuildInputs = [
    pkgs.pkg-config
    pkgs.cargo
    pkgs.rustc
    pkgs.gcc
  ];
  buildInputs = [
    pkgs.sdl3
    pkgs.sdl3-image
    pkgs.sdl3-ttf
    pkgs.sdl3-mixer
  ];
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
    pkgs.sdl3
    pkgs.sdl3-image
    pkgs.sdl3-ttf
    pkgs.sdl3-mixer
    pkgs.wayland
    pkgs.libxkbcommon
    pkgs.libGL
    pkgs.vulkan-loader
    pkgs.libx11
    pkgs.libxcursor
    pkgs.libxi
    pkgs.libxext
  ];
}
