// Sunricher SR-ZG2856-Pro — Zigbee smart remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "local";

device(#{
    zigbee_model: ["HK-ZRC-K10N-E"],
    model: "SR-ZG2856-Pro",
    vendor: "Sunricher",
    description: "Zigbee smart remote",

    extend: [
        battery(),
        custom_cluster("sunricherRemote", 65283, #{  }, #{ commands: #{ "press": #{ id: 1, parameters: [#{ "name": "messageType", "type": 32, "max": 255 }, #{ "name": "button2", "type": 32, "max": 255 }, #{ "name": "button1", "type": 32, "max": 255 }, #{ "name": "pressType", "type": 32, "max": 255 }] } } }),
        local::srzg2856pro(),
    ],
});
