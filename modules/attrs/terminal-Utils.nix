{self, ...}: {
  flake.nixosModules.terminal-utils = {...}: let
    modules = with self.nixosModules; [
      oh-my-posh
      tmux
      tuios
      yazi
      neovim
      bottom
      lazygit
      television
      terminal-tools
    ];
  in {
    imports = modules;
  };
}
