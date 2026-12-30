{
  description = "Touhou Cloud DB dev env (root)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    llm-agents.url = "github:numtide/llm-agents.nix";
  };

  outputs =
    inputs@{
      self,
      nixpkgs,
      ...
    }:
    # TODO: Re-enable "aarch64-darwin" after implementing a macOS-compatible
    # Schemathesis environment and Playwright platform configuration.
    {
      devShells = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ] (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ inputs.llm-agents.overlays.shared-nixpkgs ];
          };
          webPackage = builtins.fromJSON (builtins.readFile ./web/package.json);
          webPlaywrightVersion = webPackage.devDependencies.playwright;

          pnpm = pkgs.callPackage ./nix/packages/pnpm.nix {
            version = pkgs.lib.removePrefix "pnpm@" webPackage.packageManager;
          };
          tsrs = pkgs.callPackage ./nix/packages/tsrs.nix {
            version = webPackage.devDependencies.tsrs;
          };
          schemathesis = pkgs.callPackage ./nix/packages/schemathesis.nix { };
          python = pkgs.python3;
          playwrightBrowsers = pkgs.playwright-driver.browsers.override {
            withFirefox = false;
            withWebkit = false;
          };
        in
        assert
          pkgs.playwright-driver.version == webPlaywrightVersion
          || throw ''
            Playwright version mismatch:
            nix: ${pkgs.playwright-driver.version}
            node: ${webPlaywrightVersion}
          '';
        {
          default = pkgs.mkShell {
            buildInputs = with pkgs; [
              opencc
              openssl
            ];
            TSRS_BINARY = "${tsrs}/libexec/tsrs/tsrs";
            packages = with pkgs; [
              actionlint
              dprint
              # Keep in sync with .github/workflows/web.yml.
              just
              just-lsp
              nodejs_24
              pnpm
              prek
              sea-orm-cli
              taplo
              ty
              uv
              python
              ruff
              rust-analyzer-unwrapped
              rustup
              clang
              mold
              pkg-config
              schemathesis
              llm-agents.agent-browser
            ];
            shellHook = ''
              export PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1
              export PLAYWRIGHT_BROWSERS_PATH=${playwrightBrowsers}
              export PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=true

              export UV_PYTHON_PREFERENCE="only-system";
              export UV_PYTHON=${python}
            '';
          };
        }
      );
    };
}
