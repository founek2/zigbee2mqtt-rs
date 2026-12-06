// Third Reality 3RSP019BZ — Zigbee / BLE smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSP019BZ").

device(#{
    zigbee_model: ["3RSP019BZ"],
    model: "3RSP019BZ",
    vendor: "Third Reality",
    description: "Zigbee / BLE smart plug",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("3rPlugGen1SpecialCluster", 65283, #{ "onToOffDelay": #{ id: 1, type: 33, manufacturer_code: 4659 }, "offToOnDelay": #{ id: 2, type: 33, manufacturer_code: 4659 }, "allowBind": #{ id: 32, type: 32, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
    ],
});
