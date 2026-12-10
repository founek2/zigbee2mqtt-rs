// Insta 57004000 — Pushbutton Interface 2-gang 230V
// Port of the zigbee-herdsman-converters definition (src/devices/insta.ts, "57004000").

device(#{
    zigbee_model: ["NEXENTRO Pushbutton Interface", "57004000"],
    fingerprint: [
        #{ manufacturer_name: "Insta GmbH", model_id: "Generic UP Device", endpoints: [#{ id: 4, profile_id: 260, device_id: 261, input_clusters: [0, 3], output_clusters: [3, 4, 5, 6, 8, 25, 768] }, #{ id: 5, profile_id: 260, device_id: 261, input_clusters: [0, 3], output_clusters: [3, 4, 5, 6, 8, 25, 768] }, #{ id: 7, profile_id: 260, device_id: 515, input_clusters: [0, 3], output_clusters: [3, 4, 25, 258] }, #{ id: 242, profile_id: 41440, device_id: 97 }] },
    ],
    model: "57004000",
    vendor: "Insta",
    description: "Pushbutton Interface 2-gang 230V",
    endpoints: #{ e1: 4, e2: 5, cover: 7 },
    multi_endpoint: true,

    exposes: [
        e::action(["on_e1", "off_e1", "toggle_e1", "recall_*_e1", "brightness_stop_e1", "brightness_move_*_e1", "on_e2", "off_e2", "toggle_e2", "recall_*_e2", "brightness_stop_e2", "brightness_move_*_e2", "close_cover", "open_cover", "stop_cover"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_toggle(), fz::command_recall(), fz::command_move(), fz::command_stop(), fz::command_cover_open(), fz::command_cover_close(), fz::command_cover_stop()],

    configure: [
        zcl::set_power_source("Mains (single phase)"),
    ],
});
