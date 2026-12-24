// Ubisys C4 — Control unit C4
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "C4").

import "local";

device(#{
    zigbee_model: ["C4 (5504)"],
    model: "C4",
    vendor: "Ubisys",
    description: "Control unit C4",
    ota: true,

    exposes: [
        e::action(["toggle_s1", "toggle_s2", "toggle_s3", "toggle_s4", "on_s1", "on_s2", "on_s3", "on_s4",
                   "off_s1", "off_s2", "off_s3", "off_s4", "recall_*_s1", "recal_*_s2", "recall_*_s3",
                   "recal_*_s4", "brightness_move_up_s1", "brightness_move_up_s2", "brightness_move_up_s3",
                   "brightness_move_up_s4", "brightness_move_down_s1", "brightness_move_down_s2",
                   "brightness_move_down_s3", "brightness_move_down_s4", "brightness_stop_s1",
                   "brightness_stop_s2", "brightness_stop_s3", "brightness_stop_s4", "cover_open_s5",
                   "cover_close_s5", "cover_stop_s5", "cover_open_s6", "cover_close_s6", "cover_stop_s6"]),
    ],

    from_zigbee: [fz::command_toggle(), fz::command_on(), fz::command_off(), fz::command_recall(),
                  fz::command_move(), fz::command_stop(), fz::command_cover_open(), fz::command_cover_close(),
                  fz::command_cover_stop(), local::fz_configure_device_setup()],
    to_zigbee: [local::tz_configure_device_setup()],
    endpoints: [["s1", 1], ["s2", 2], ["s3", 3], ["s4", 4], ["s5", 5], ["s6", 6]],
    multi_endpoint: true,

    extend: [local::device_setup_cluster()],

    configure: configure(),
});

fn configure() {
    let actions = [];
    for ep in [1, 2, 3, 4] {
        for cluster in ["genScenes", "genOnOff", "genLevelCtrl"] {
            actions.push(zcl::bind(cluster, #{ endpoint: ep }));
        }
    }
    for ep in [5, 6] {
        for cluster in ["genScenes", "closuresWindowCovering"] {
            actions.push(zcl::bind(cluster, #{ endpoint: ep }));
        }
    }
    actions
}
