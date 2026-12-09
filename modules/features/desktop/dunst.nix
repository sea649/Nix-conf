{...}: {
  flake.nixosModules.dunst = {...}: {
    services.dunst = {
      enable = true;
      settings = {
        global = {
          # -- Display --
          monitor = 0;
          follow = "keyboard";

          # -- Geometry --
          width = 400;
          height = "(0, 300)";
          origin = "top-right";
          offset = "(10, 50)";
          notification_limit = 10;

          # -- Progress bar --
          progress_bar = true;
          progress_bar_height = 6;
          progress_bar_frame_width = 0;
          progress_bar_min_width = 150;
          progress_bar_max_width = 300;
          progress_bar_corner_radius = 0;
          indicate_hidden = true;
          separator_height = 0;
          padding = 8;
          horizontal_padding = 8;
          text_icon_padding = 0;
          frame_width = 2;
          gap_size = 8;
          separator_color = "frame";
          sort = true;
          idle_threshold = 120;

          # -- Text --
          font = "Maple Mono NF ExtraBold";
          line_height = 0;
          markup = "full";
          format = "<b>%s</b>\n%b";
          alignment = "left";
          vertical_alignment = "center";
          show_age_threshold = -1;
          ellipsize = "middle";
          ignore_newline = "no";
          stack_duplicates = true;
          hide_duplicate_count = false;
          show_indicators = "yes";
          enable_posix_regex = true;

          # -- Icons --
          enable_recursive_icon_lookup = true;
          icon_theme = "Papirus";
          icon_position = "left";
          min_icon_size = 32;
          max_icon_size = 64;

          # -- History --
          sticky_history = false;
          history_length = 25;

          # -- Misc & Advanced --
          dmenu = "fsel --dmenu";
          browser = "xdg-open";
          corner_radius = 0;

          # -- Wayland --
          layer = "overlay";

          # -- Mouse --
          mouse_left_click = "close_current";
          mouse_middle_click = "do_action, close_current";
          mouse_right_click = "close_all";
        };

        urgency_low = {
          background = "#313244E6";
          foreground = "#cdd6f4";
          frame_color = "#b4befe";
          timeout = 3;
        };

        urgency_normal = {
          background = "#313244E6";
          foreground = "#cdd6f4";
          frame_color = "#cba6f7";
          timeout = 5;
        };

        urgency_critical = {
          background = "#313244E6";
          foreground = "#cdd6f4";
          frame_color = "#f38ba8";
          timeout = 7;
        };

        osd = {
          appname = "osd";
          icon_position = "off";
          history_ignore = true;
          highlight = "#cba6f7";
        };
      };
    };
  };
}
