// Feibit SSA01ZB — Smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SSA01ZB").

device(#{
    zigbee_model: ["FNB56-SMF06FB1.6", "FNB56-SMF06FB2.0"],
    model: "SSA01ZB",
    vendor: "Feibit",
    description: "Smoke detector",

    exposes: [
        e::smoke(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_smoke_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::battery_alarm_state(#{ endpoint: 1 }),
    ],
});
