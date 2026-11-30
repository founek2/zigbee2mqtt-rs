// Heiman HS2SW3A/HS2SW3A-N — Smart switch - 3 gang with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2SW3A/HS2SW3A-N").

device(#{
    zigbee_model: ["HS2SW3L-EF-3.0", "HS2SW3L-EFR-3.0", "HS2SW3A-N", "HS6SW3A-W-EF-3.0", "HS5SW3A-W-EF-3.0"],
    fingerprint: [
        #{ model_id: "HS2SW3A-EF-3.0", manufacturer_name: "HEIMAN" },
        #{ model_id: "HS2SW3A-EFR-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2SW3A/HS2SW3A-N",
    vendor: "Heiman",
    description: "Smart switch - 3 gang with neutral wire",
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("center"),
        e::switch_().with_endpoint("right"),
        e::device_temperature(),
    ],

    from_zigbee: [fz::on_off(), fz::device_temperature()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::report("genDeviceTempCfg", "currentTemperature", 300, 3600, 1, #{ endpoint: 1 }),
    ],
});
