// ELECRAM Ramses_esp32c6 — RAMSES II RF-to-Zigbee bridge (ESP32-C6)
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "Ramses_esp32c6").
// Only the custom clusters: the RAMSES II traffic is handled outside zigbee2mqtt.

device(#{
    zigbee_model: ["Ramses_esp32c6"],
    model: "Ramses_esp32c6",
    vendor: "ELECRAM",
    description: "RAMSES II RF-to-Zigbee bridge (ESP32-C6)",
    ota: true,

    extend: [
        custom_cluster("ramsesRxCluster", 64512, #{  }, #{ commands: #{ "sendText": #{ id: 0, parameters: [#{ "name": "text", "type": 66 }] } }, commands_response: #{ "receiveChunk": #{ id: 2, parameters: [#{ "name": "message_id", "type": 35 }, #{ "name": "sequence", "type": 32 }, #{ "name": "total", "type": 32 }, #{ "name": "text", "type": 66 }] }, "ackText": #{ id: 1, parameters: [#{ "name": "text", "type": 66 }] } } }),
        custom_cluster("ramsesTxCluster", 64513, #{  }, #{ commands: #{ "setText": #{ id: 0, parameters: [#{ "name": "text", "type": 66 }] }, "sendChunk": #{ id: 2, parameters: [#{ "name": "message_id", "type": 35 }, #{ "name": "sequence", "type": 32 }, #{ "name": "total", "type": 32 }, #{ "name": "text", "type": 66 }] }, "nativeMode": #{ id: 3, parameters: [#{ "name": "enabled", "type": 16 }] } }, commands_response: #{ "ackChunk": #{ id: 1, parameters: [#{ "name": "text", "type": 66 }] } } }),
    ],

    configure: [
        zcl::computed(|meta| {
            let endpoint = meta.device.get_endpoint(10);
            if endpoint == () {
                throw "Cannot read properties of undefined (reading 'supportsOutputCluster')";
            }
            // genOta
            if endpoint.output_clusters.contains(25) {
                [zcl::command("ramsesTxCluster", "nativeMode", #{ enabled: true }, #{ endpoint: 10, disable_default_response: true })]
            } else {
                []
            }
        }),
    ],
});
