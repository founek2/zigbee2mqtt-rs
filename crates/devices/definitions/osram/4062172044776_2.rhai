// OSRAM 4062172044776_2 — Zigbee 3.0 DALI CONV LI dimmer for DALI-based luminaires (one device and pushbutton)
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4062172044776_2").

device(#{
    fingerprint: [
        #{ model_id: "Zigbee 3.0 DALI CONV LI", endpoints: [#{ id: 10 }, #{ id: 25 }, #{ id: 242 }] },
        #{ model_id: "Zigbee 3.0 DALI CONV LI\u0000", endpoints: [#{ id: 10 }, #{ id: 25 }, #{ id: 242 }] },
    ],
    model: "4062172044776_2",
    vendor: "OSRAM",
    description: "Zigbee 3.0 DALI CONV LI dimmer for DALI-based luminaires (one device and pushbutton)",
    ota: true,

    exposes: [
        e::action(["toggle", "brightness_move_up", "brightness_move_down", "brightness_stop"]),
    ],

    from_zigbee: [fz::command_toggle(), fz::command_move(), fz::command_stop()],

    extend: [
        ledvance_light(#{ power_on_behavior: false, configure_reporting: true }),
    ],

    // The pushbutton (endpoint 25) controls the light (endpoint 10) out of the box: record those
    // bindings so they can be removed
    on_event: [#{ events: ["deviceInterview"],
        actions: |event, meta| [
            zcl::record_binding("genOnOff", #{ endpoint: 25, target: meta.device.ieee_address, target_endpoint: 10 }),
            zcl::record_binding("genLevelCtrl", #{ endpoint: 25, target: meta.device.ieee_address, target_endpoint: 10 }),
        ] }],
});
