// Tuya TS0003 — 3 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0003").
// meta.disableDefaultResponse is not reproduced: commands are sent without that flag.

device(#{
    zigbee_model: ["TS0003"],
    model: "TS0003",
    vendor: "Tuya",
    description: "3 gang switch",
    white_label: [
        #{ vendor: "BSEED", model: "TS0003", description: "Zigbee switch" },
        #{ vendor: "Tuya", model: "TS0003_1", description: "3 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_ouwfc1qj" }] },
        #{ vendor: "Zemismart", model: "TB26-3", description: "3 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_eqsair32" }] },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        on_off(#{ endpoint_names: ["left", "center", "right"], power_on_behavior: false }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
