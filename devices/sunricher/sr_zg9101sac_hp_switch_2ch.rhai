// Sunricher SR-ZG9101SAC-HP-SWITCH-2CH — Zigbee 2 channels switch
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9101SAC-HP-SWITCH-2CH").

device(#{
    fingerprint: [
        #{ model_id: "ON/OFF(2CH)", manufacturer_name: "Sunricher", priority: 1 },
    ],
    model: "SR-ZG9101SAC-HP-SWITCH-2CH",
    vendor: "Sunricher",
    description: "Zigbee 2 channels switch",
    white_label: [
        #{ vendor: "LED-Trading", model: "UP-SA-9127D", description: "2 channels AC switch" },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]], multi_endpoint_skip: ["power", "energy", "current", "voltage"] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
        electricity_meter(),
        identify(),
        commands_on_off(#{ endpoint_names: ["l1", "l2"] }),
        sunricher::external_switch_type(),
    ],
});
