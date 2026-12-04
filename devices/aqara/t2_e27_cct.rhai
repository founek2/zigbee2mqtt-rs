// Aqara T2_E27_CCT — E27 CCT led bulb
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.agl002").

fn lumi_read(id) {
    zcl::read("manuSpecificLumi", [id], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 })
}

device(#{
    zigbee_model: ["lumi.light.agl002", "lumi.light.agl004", "lumi.light.agl006", "lumi.light.agl008"],
    model: "T2_E27_CCT",
    vendor: "Aqara",
    description: "E27 CCT led bulb",
    white_label: [
        #{ vendor: "Aqara", model: "T2_GU10_CCT", description: "GU10 CCT led bulb",
           fingerprint: [#{ model_id: "lumi.light.agl006" }, #{ model_id: "lumi.light.agl008" }] },
        #{ vendor: "Aqara", model: "T2_E26_CCT", description: "E26 CCT led bulb",
           fingerprint: [#{ model_id: "lumi.light.agl002" }] },
    ],
    ota: true,

    configure: [
        lumi_read(0x0515),
        lumi_read(0x0516),
        lumi_read(0x0528),
        lumi_read(0x052c),
        zcl::read("genLevelCtrl", [0x0012], #{ endpoint: 1 }),
        zcl::read("genLevelCtrl", [0x0013], #{ endpoint: 1 }),
    ],

    extend: [
        lumi::light(#{ color_temp: true, color_temp_range: [153, 370] }),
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
    ],
});
