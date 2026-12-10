// Lonsonho QS-Zigbee-S05-LN — 1 gang switch module with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "QS-Zigbee-S05-LN").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TYZB01_ncutbjdi" },
    ],
    model: "QS-Zigbee-S05-LN",
    vendor: "Lonsonho",
    description: "1 gang switch module with neutral wire",
    to_zigbee: [tz::TYZB01_on_off()],

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
    ],
});
