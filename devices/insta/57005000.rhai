// Insta 57005000 — Switching Actuator Mini with input for wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/insta.ts, "57005000").

device(#{
    zigbee_model: ["NEXENTRO Switching Actuator", "57005000"],
    fingerprint: [
        #{ manufacturer_name: "Insta GmbH", model_id: "Generic UP Device", endpoints: [#{ id: 1, profile_id: 260, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 4096], output_clusters: [25] }, #{ id: 4, profile_id: 260, device_id: 261, input_clusters: [0, 3], output_clusters: [3, 4, 5, 6, 8, 25, 768] }, #{ id: 242, profile_id: 41440, device_id: 97 }] },
    ],
    model: "57005000",
    vendor: "Insta",
    description: "Switching Actuator Mini with input for wall switch",

    exposes: [
        e::switch_(),
    ],

    from_zigbee: [fz::on_off(), fz::command_on(), fz::command_off()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
