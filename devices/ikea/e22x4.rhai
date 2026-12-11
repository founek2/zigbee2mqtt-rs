// IKEA E22x4 — TRETAKT smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E22x4").

device(#{
    zigbee_model: ["TRETAKT Smart plug"],
    model: "E22x4",
    vendor: "IKEA",
    description: "TRETAKT smart plug",
    white_label: [
        #{ vendor: "IKEA", model: "E2204", description: "E2204 (EU)" },
        #{ vendor: "IKEA", model: "E2214", description: "E2214 (CH)" },
    ],
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaSmartPlug", 64645, #{ "childLock": #{ id: 0, type: 16 }, "ledEnable": #{ id: 1, type: 16 } }, #{ manufacturer_code: 4476 }),
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        on_off(),
        binary(#{ name: "child_lock", cluster: "manuSpecificIkeaSmartPlug", attribute: #{ id: 0, type: 16 }, entity_category: "config", value_off: ["UNLOCK", 0], value_on: ["LOCK", 1], description: "Enables/disables physical input on the device.", manufacturer_code: 4476 }),
        ikea::smart_plug_led_enable(),
        identify(),
    ],
});
