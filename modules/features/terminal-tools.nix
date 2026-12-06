{moduleWithSystem, ...}: {
  flake.nixosModules.terminal-tools = moduleWithSystem (
    {inputs', ...}: {pkgs, ...}: {
      environment.systemPackages = with pkgs; [
        fd
        ripgrep
        jq
        eza
        bat
        zoxide
        fzf
        cliphist
        wl-clipboard
        microfetch
        glow
        yt-dlp
        gh
        btop
        inputs'.rsvp-reader.packages.default
      ];
    }
  );
}
