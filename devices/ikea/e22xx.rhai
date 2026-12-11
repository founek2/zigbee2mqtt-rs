// IKEA E22xx — INSPELNING smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E22xx").

device(#{
    zigbee_model: ["INSPELNING Smart plug"],
    model: "E22xx",
    vendor: "IKEA",
    description: "INSPELNING smart plug",
    white_label: [
        #{ vendor: "IKEA", model: "E2206", description: "INSPELNING smart plug (EU)" },
        #{ vendor: "IKEA", model: "E2220", description: "INSPELNING smart plug (US)" },
        #{ vendor: "IKEA", model: "E2223", description: "INSPELNING smart plug (UK)" },
        #{ vendor: "IKEA", model: "E2224", description: "INSPELNING smart plug (CH)" },
    ],
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaSmartPlug", 64645, #{ "childLock": #{ id: 0, type: 16 }, "ledEnable": #{ id: 1, type: 16 } }, #{ manufacturer_code: 4476 }),
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        on_off(),
        binary(#{ name: "child_lock", cluster: "manuSpecificIkeaSmartPlug", attribute: #{ id: 0, type: 16 }, entity_category: "config", value_off: ["UNLOCK", 0], value_on: ["LOCK", 1], description: "Enables/disables physical input on the device.", manufacturer_code: 4476 }),
        ikea::smart_plug_led_enable(),
        identify(),
        electricity_meter(),
    ],

    configure: [
        zcl::report("haElectricalMeasurement", "acPowerDivisor", 10, 65000, 1, #{ endpoint: 1 }),
    ],
});
