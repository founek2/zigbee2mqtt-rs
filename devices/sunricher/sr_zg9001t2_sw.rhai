// Sunricher SR-ZG9001T2-SW — Zigbee 2-gang touch panel
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9001T2-SW").

device(#{
    fingerprint: [
        #{ model_id: "ON/OFF (2CH)", manufacturer_name: "Somfy" },
        #{ model_id: "ON/OFF (2CH)", manufacturer_name: "Sunricher" },
    ],
    model: "SR-ZG9001T2-SW",
    vendor: "Sunricher",
    description: "Zigbee 2-gang touch panel",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        on_off(#{ endpoint_names: ["1", "2"] }),
        commands_on_off(#{ endpoint_names: ["1", "2"] }),
        identify(),
        sunricher::external_switch_type(),
    ],
});
