{
  description = "Touhou Cloud DB";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane/v0.25.0";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    llm-agents.url = "github:numtide/llm-agents.nix";
  };

  outputs =
    {
      nixpkgs,
      crane,
      rust-overlay,
      llm-agents,
      ...
    }:
    let
      # TODO: Re-enable "aarch64-darwin" after implementing a macOS-compatible
      # Schemathesis environment and Playwright platform configuration.
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      server = forAllSystems (
        system:
        import ./nix/server.nix {
          pkgs = nixpkgs.legacyPackages.${system};
          inherit crane rust-overlay;
        }
      );
      web = forAllSystems (
        system:
        import ./nix/web.nix {
          pkgs = nixpkgs.legacyPackages.${system};
        }
      );
    in
    {
      packages = forAllSystems (system: {
        server = server.${system}.package;
        web = web.${system}.package;
      });

      checks = forAllSystems (system: server.${system}.checks // web.${system}.checks);

      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          webShell = web.${system}.devShell;
          serverShell = pkgs.mkShell {
            buildInputs = with pkgs; [
              opencc
              openssl
            ];
            packages = with pkgs; [
              rustup
              clang
              mold
              pkg-config
            ];
          };

          schemathesis = pkgs.callPackage ./nix/packages/schemathesis.nix { };
          python = pkgs.python3;
        in
        {
          server = serverShell;
          web = webShell;

          default = pkgs.mkShell {
            inputsFrom = [
              serverShell
              webShell
            ];
            packages = with pkgs; [
              actionlint
              dprint
              just-lsp
              prek
              sea-orm-cli
              taplo
              ty
              uv
              python
              ruff
              rust-analyzer-unwrapped
              schemathesis
              (pkgs.extend llm-agents.overlays.shared-nixpkgs).llm-agents.agent-browser
            ];
            shellHook = ''
              export UV_PYTHON_PREFERENCE="only-system";
              export UV_PYTHON=${python}
            '';
          };
        }
      );
    };
}
