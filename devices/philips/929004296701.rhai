// Philips 929004296701 — Hue wired on/off switch (1 channel)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004296701").

device(#{
    zigbee_model: ["LOM013"],
    model: "929004296701",
    vendor: "Philips",
    description: "Hue wired on/off switch (1 channel)",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 11]] }),
        identify(#{ endpoint_names: ["l1"] }),
        on_off(#{ endpoint_names: ["l1"] }),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
    ],
});
