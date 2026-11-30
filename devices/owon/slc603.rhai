// OWON SLC603 — Zigbee remote dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "SLC603").

device(#{
    zigbee_model: ["SLC603"],
    model: "SLC603",
    vendor: "OWON",
    description: "Zigbee remote dimmer",

    exposes: [
        e::battery(),
        e::battery_low(),
        e::action(["toggle", "brightness_step_up", "brightness_step_down", "color_temperature_step_up", "color_temperature_step_down"]),
    ],

    from_zigbee: [fz::battery(), fz::command_toggle(), fz::command_step(), fz::command_step_color_temperature()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
