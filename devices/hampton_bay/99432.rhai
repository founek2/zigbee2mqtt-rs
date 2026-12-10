// Hampton Bay 99432 — Universal wink enabled white ceiling fan premier remote control
// Port of the zigbee-herdsman-converters definition (src/devices/hampton_bay.ts, "99432").

device(#{
    zigbee_model: ["HDC52EastwindFan", "HBUniversalCFRemote"],
    model: "99432",
    vendor: "Hampton Bay",
    description: "Universal wink enabled white ceiling fan premier remote control",
    disable_default_response: true,

    exposes: [
        e::fan().with_state("fan_state").with_modes(["low", "medium", "high", "on", "smart"]),
    ],

    from_zigbee: [fz::fan()],
    to_zigbee: [tz::fan_mode()],

    extend: [
        light(#{ configure_reporting: true }),
        force_power_source("Mains (single phase)"),
    ],

    configure: [
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::report("hvacFanCtrl", "fanMode", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
