// Aqara LGYCDD01LM — LED Strip T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.acn132").

fn lumi_read(id) {
    zcl::read("manuSpecificLumi", [id], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 })
}

device(#{
    zigbee_model: ["lumi.light.acn132"],
    model: "LGYCDD01LM",
    vendor: "Aqara",
    description: "LED Strip T1",
    white_label: [
        #{ vendor: "Aqara", model: "RLS-K01D" },
    ],
    ota: true,

    configure: [
        lumi_read(0x0515),
        lumi_read(0x0516),
        lumi_read(0x0517),
        lumi_read(0x051b),
        lumi_read(0x051c),
        lumi_read(0x051d),
        lumi_read(0x051e),
        lumi_read(0x051f),
        lumi_read(0x0520),
        lumi_read(0x0523),
        lumi_read(0x0527),
        lumi_read(0x0530),
        zcl::read("genLevelCtrl", [0x0012], #{ endpoint: 1 }),
        zcl::read("genLevelCtrl", [0x0013], #{ endpoint: 1 }),
    ],

    extend: [
        lumi::light(#{ color_temp: true, color: #{ modes: ["xy"] }, color_temp_range: [153, 370] }),
        force_power_source("Mains (single phase)"),
        identify(),
        lumi::power_on_behavior(#{ lookup: [["on", 0], ["previous", 1], ["off", 2]] }),
        lumi::zigbee_ota(),
        lumi::dimming_range_min(),
        lumi::dimming_range_max(),
        lumi::on_off_duration(),
        lumi::off_on_duration(),
        numeric(#{
            name: "length",
            value_min: 1,
            value_max: 10,
            value_step: 0.2,
            scale: 5,
            unit: "m",
            cluster: "manuSpecificLumi",
            attribute: #{ id: 0x051b, type: 0x20 },
            description: "LED strip length (5 x 20cm segments per meter)",
            entity_category: "config",
            manufacturer_code: lumi::MANUFACTURER_CODE,
        }),
        binary(#{
            name: "audio",
            value_on: ["ON", 1],
            value_off: ["OFF", 0],
            cluster: "manuSpecificLumi",
            attribute: #{ id: 0x051c, type: 0x20 },
            description: "Audio sync mode",
            manufacturer_code: lumi::MANUFACTURER_CODE,
        }),
        enum_lookup(#{
            name: "audio_sensitivity",
            lookup: [["low", 0], ["high", 2]],
            cluster: "manuSpecificLumi",
            attribute: #{ id: 0x051e, type: 0x20 },
            description: "Audio sync sensitivity",
            manufacturer_code: lumi::MANUFACTURER_CODE,
        }),
        enum_lookup(#{
            name: "audio_effect",
            lookup: [["random", 0], ["blink", 1], ["rainbow", 2], ["wave", 3]],
            cluster: "manuSpecificLumi",
            attribute: #{ id: 0x051d, type: 0x23 },
            description: "Audio effect",
            manufacturer_code: lumi::MANUFACTURER_CODE,
        }),
        lumi::rgb_effect(#{ lookup: [["breathing", 0], ["rainbow1", 1], ["chasing", 2], ["flash", 3], ["hopping", 4], ["rainbow2", 5], ["flicker", 6], ["dash", 7]] }),
        lumi::rgb_effect_speed(),
        lumi::rgb_effect_segments(),
        lumi::rgb_effect_colors(),
        lumi::segment_colors(),
    ],
});
