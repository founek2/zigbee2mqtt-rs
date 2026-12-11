// IKEA E2213 — SOMRIG shortcut button
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2213").

device(#{
    zigbee_model: ["SOMRIG shortcut button"],
    model: "E2213",
    vendor: "IKEA",
    description: "SOMRIG shortcut button",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        custom_cluster("tradfriButton", 64640, #{  }, #{ manufacturer_code: 4476, commands: #{ "action1": #{ id: 1, parameters: [#{ "name": "data", "type": 32, "max": 255 }] }, "action2": #{ id: 2, parameters: [#{ "name": "data", "type": 32, "max": 255 }] }, "action3": #{ id: 3, parameters: [#{ "name": "data", "type": 32, "max": 255 }] }, "action4": #{ id: 4, parameters: [#{ "name": "data", "type": 32, "max": 255 }] }, "action6": #{ id: 6, parameters: [#{ "name": "data", "type": 32, "max": 255 }] } } }),
        bind_cluster(#{ cluster: "genPollCtrl", cluster_type: "input" }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        identify(#{ is_sleepy: true }),
        ikea::dots_click(#{ endpoint_names: ["1", "2"] }),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
