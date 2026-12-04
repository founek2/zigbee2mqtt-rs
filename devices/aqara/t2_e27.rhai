// Aqara T2_E27 — E27 RGB led bulb
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.agl001").

fn lumi_read(id) {
    zcl::read("manuSpecificLumi", [id], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 })
}

device(#{
    zigbee_model: ["lumi.light.agl001", "lumi.light.agl003", "lumi.light.agl005", "lumi.light.agl007"],
    model: "T2_E27",
    vendor: "Aqara",
    description: "E27 RGB led bulb",
    white_label: [
        #{ vendor: "Aqara", model: "T2_GU10", description: "GU10 RGB led bulb",
           fingerprint: [#{ model_id: "lumi.light.agl005" }, #{ model_id: "lumi.light.agl007" }] },
        #{ vendor: "Aqara", model: "T2_E26", description: "E26 RGB led bulb",
           fingerprint: [#{ model_id: "lumi.light.agl001" }] },
    ],
    ota: true,

    configure: [
        lumi_read(0x0515),
        lumi_read(0x0516),
        lumi_read(0x051f),
        lumi_read(0x0520),
        lumi_read(0x0523),
        lumi_read(0x0528),
        lumi_read(0x052c),
        zcl::read("genLevelCtrl", [0x0012], #{ endpoint: 1 }),
        zcl::read("genLevelCtrl", [0x0013], #{ endpoint: 1 }),
    ],

    extend: [
        lumi::light(#{ color_temp: true, color: true, color_temp_range: [111, 500] }),
        lumi::power_on_behavior(#{ lookup: [["off", 0], ["on", 1], ["reverse", 2], ["restore", 3]] }),
        identify(),
        force_power_source("Mains (single phase)"),
        lumi::zigbee_ota(),
        lumi::dimming_range_min(),
        lumi::dimming_range_max(),
        lumi::off_on_duration(),
        lumi::on_off_duration(),
        lumi::transition_curve_curvature(),
        lumi::transition_initial_brightness(),
        lumi::rgb_effect(#{ lookup: [["off", 0], ["breathing", 1], ["candlelight", 2], ["fading", 3], ["flash", 4]] }),
        lumi::rgb_effect_speed(),
        lumi::rgb_effect_colors(),
    ],
});
