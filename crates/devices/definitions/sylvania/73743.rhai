// Sylvania 73743 — Lightify Smart Dimming Switch
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73743").

device(#{
    zigbee_model: ["LIGHTIFY Dimming Switch"],
    fingerprint: [
        // The IDs below are from ZHA (zhaquirks/centralite/cl_3130.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "3130", manufacturer_name: "CentraLite" },
    ],
    model: "73743",
    vendor: "Sylvania",
    description: "Lightify Smart Dimming Switch",
    ota: true,

    exposes: [
        e::battery(),
        e::action(["up", "up_hold", "down", "down_hold", "up_release", "down_release"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
