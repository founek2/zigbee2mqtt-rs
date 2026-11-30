// Heiman HS2SW2A/HS2SW2A-N — Smart switch - 2 gang with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2SW2A/HS2SW2A-N").

device(#{
    zigbee_model: ["HS2SW2L-EF-3.0", "HS2SW2L-EFR-3.0", "HS2SW2A-N", "HS6SW2A-W-EF-3.0", "HS5SW2A-W-EF-3.0", "RT0102"],
    fingerprint: [
        #{ model_id: "HS2SW2A-EF-3.0", manufacturer_name: "HEIMAN" },
        #{ model_id: "HS2SW2A-EFR-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2SW2A/HS2SW2A-N",
    vendor: "Heiman",
    description: "Smart switch - 2 gang with neutral wire",
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
        e::device_temperature(),
    ],

    from_zigbee: [fz::on_off(), fz::device_temperature()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genDeviceTempCfg", "currentTemperature", 300, 3600, 1, #{ endpoint: 1 }),
    ],
});
