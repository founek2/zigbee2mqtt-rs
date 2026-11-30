// Heiman HS2SW1A/HS2SW1A-N — Smart switch - 1 gang with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2SW1A/HS2SW1A-N").

device(#{
    zigbee_model: ["HS2SW1L-EF-3.0", "HS2SW1L-EFR-3.0", "HS2SW1A-N", "HS6SW1A-W-EF-3.0", "HS5SW1A-W-EF-3.0"],
    fingerprint: [
        #{ model_id: "HS2SW1A-EF-3.0", manufacturer_name: "HEIMAN" },
        #{ model_id: "HS2SW1A-EFR-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2SW1A/HS2SW1A-N",
    vendor: "Heiman",
    description: "Smart switch - 1 gang with neutral wire",

    exposes: [
        e::switch_(),
        e::device_temperature(),
    ],

    from_zigbee: [fz::on_off(), fz::device_temperature()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genDeviceTempCfg", "currentTemperature", 300, 3600, 1, #{ endpoint: 1 }),
    ],
});
