// Ekaza Mercurio-3 — Smart 3-channel switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "Mercurio-3").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_dyzkbcip" },
    ],
    model: "Mercurio-3",
    vendor: "Ekaza",
    description: "Smart 3-channel switch",

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        tuya::on_off(#{ power_outage_memory: true, indicator_mode: true, on_off_countdown: true, endpoints: ["l1", "l2", "l3"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
