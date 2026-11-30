// Atsmart Z6 — 3 gang smart wall switch (no neutral wire)
// Port of the zigbee-herdsman-converters definition (src/devices/atsmart.ts, "Z6").

device(#{
    zigbee_model: ["Z601", "Z602", "Z603", "Z604"],
    model: "Z6",
    vendor: "Atsmart",
    description: "3 gang smart wall switch (no neutral wire)",

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        on_off(#{ endpoint_names: ["left", "center", "right"] }),
    ],
});
