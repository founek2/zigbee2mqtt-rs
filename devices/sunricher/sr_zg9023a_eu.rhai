// Sunricher SR-ZG9023A-EU — 4 ports switch with 2 usb ports (no metering)
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9023A-EU").

device(#{
    zigbee_model: ["SR-ZG9023A-EU"],
    model: "SR-ZG9023A-EU",
    vendor: "Sunricher",
    description: "4 ports switch with 2 usb ports (no metering)",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4], ["l5", 5]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4", "l5"] }),
    ],
});
