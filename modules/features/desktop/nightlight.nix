{...}: {
  flake.nixosModules.nightlight = {pkgs, ...}: {
    environment.systemPackages = [
      pkgs.wlsunset
      (pkgs.writeShellApplication {
        name = "nightlight-toggle";
        runtimeInputs = [pkgs.systemd pkgs.libnotify];
        text = ''
          if systemctl --user is-active --quiet wlsunset.service; then
            systemctl --user stop wlsunset.service
            notify-send -u low -a osd "Night light" "off"
          else
            systemctl --user start wlsunset.service
            notify-send -u low -a osd "Night light" "on"
          fi
        '';
      })
    ];

    systemd.user.services.wlsunset = {
      description = "wlsunset night light";
      partOf = ["graphical-session.target"];
      wantedBy = ["graphical-session.target"];
      serviceConfig = {
        ExecStart = "${pkgs.wlsunset}/bin/wlsunset -S 07:00 -s 19:00 -t 4000 -T 6500";
        Restart = "on-failure";
        RestartSec = 5;
      };
    };
  };
}
