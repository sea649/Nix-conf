{...}: {
  flake.nixosModules.opencode-launcher = {pkgs, ...}: {
    environment.systemPackages = [
      (pkgs.writeShellApplication {
        name = "opencode-launcher";
        runtimeInputs = [
          pkgs.opencode
          pkgs.fzf
          pkgs.findutils
        ];
        text = ''
          set -euo pipefail
          dir=$(tv dirs)
          cd "$dir"
          exec opencode
        '';
      })
    ];
  };
}
