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
  ];
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
    pkgs.sdl3
    pkgs.sdl3-image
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
