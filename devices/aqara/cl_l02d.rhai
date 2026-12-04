// Aqara CL-L02D — Ceiling light T1M
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.acn032").

fn lumi_read(id) {
    zcl::read("manuSpecificLumi", [id], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 })
}

device(#{
    zigbee_model: ["lumi.light.acn032", "lumi.light.acn031"],
    model: "CL-L02D",
    vendor: "Aqara",
    description: "Ceiling light T1M",
    white_label: [
        #{ vendor: "Aqara", model: "HCXDD12LM", description: "Ceiling light T1",
           fingerprint: [#{ model_id: "lumi.light.acn031" }] },
    ],
    ota: true,

    configure: [
        lumi_read(0x0515),
        lumi_read(0x0516),
        lumi_read(0x051f),
        lumi_read(0x0520),
        lumi_read(0x0522),
        lumi_read(0x0523),
        zcl::read("genLevelCtrl", [0x0012], #{ endpoint: 1 }),
        zcl::read("genLevelCtrl", [0x0013], #{ endpoint: 1 }),
    ],

    extend: [
        device_endpoints(#{ endpoints: [["white", 1], ["rgb", 2]] }),
        lumi::light(#{ color_temp: true, endpoint_names: ["white"] }),
        lumi::light(#{
            color_temp: true,
            device_temperature: false,
            power_outage_count: false,
            color: #{ modes: ["xy"] },
            endpoint_names: ["rgb"],
        }),
        force_power_source("Mains (single phase)"),
        lumi::power_on_behavior(#{ lookup: [["on", 0], ["previous", 1], ["off", 2]] }),
        identify(),
        lumi::zigbee_ota(),
        lumi::dimming_range_min(),
        lumi::dimming_range_max(),
        lumi::on_off_duration(),
        lumi::off_on_duration(),
        lumi::t1m_effect(),
        lumi::rgb_effect_speed(),
        lumi::rgb_effect_colors(),
        lumi::segment_colors(),
    ],
});
