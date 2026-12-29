{
  description = "Hydra development shell";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAllSystems (
        pkgs:
        let
          sdlLibs = [
            pkgs.sdl3
            pkgs.sdl3-image
            pkgs.sdl3-ttf
            pkgs.sdl3-mixer
          ];
        in
        {
          default = pkgs.mkShell {
            nativeBuildInputs = [
              pkgs.pkg-config
              pkgs.cargo
              pkgs.rustc
              pkgs.gcc
            ];

            buildInputs = sdlLibs;

            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (
              sdlLibs
              ++ [
                pkgs.wayland
                pkgs.libxkbcommon
                pkgs.libGL
                pkgs.vulkan-loader
                pkgs.libx11
                pkgs.libxcursor
                pkgs.libxi
                pkgs.libxext
              ]
            );
          };
        }
      );
    };
}
