// Philips 929004296801 — Hue wired wall switch module 2 channel
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004296801").

device(#{
    zigbee_model: ["LOM014"],
    model: "929004296801",
    vendor: "Philips",
    description: "Hue wired wall switch module 2 channel",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 11], ["l2", 12]] }),
        identify(#{ endpoint_names: ["l1", "l2"] }),
        on_off(#{ endpoint_names: ["l1", "l2"], power_on_behavior: true }),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
    ],
});
