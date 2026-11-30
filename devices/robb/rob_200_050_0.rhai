// ROBB ROB_200-050-0 — 4 port switch with 2 usb ports (no metering)
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-050-0").

device(#{
    zigbee_model: ["ROB_200-050-0"],
    model: "ROB_200-050-0",
    vendor: "ROBB",
    description: "4 port switch with 2 usb ports (no metering)",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9023A(EU)" },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4], ["l5", 5]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4", "l5"] }),
    ],
});
