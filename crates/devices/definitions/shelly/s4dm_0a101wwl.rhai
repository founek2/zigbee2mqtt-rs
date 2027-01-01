// Shelly S4DM-0A101WWL — Dimmer Gen4 (also "Dimmer US")
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Wi-Fi setup over Shelly's custom cluster on endpoint 239 (profile 0xC001) is native.
// SW1 / SW2 (endpoints 2 / 3) report every press as a genScenes recall. herdsman's `version:
// "0.0.1"` (re-configure paired devices for the new input bindings) isn't ported: a definition
// version is not compared with `configured`.

device(#{
    fingerprint: [
        #{ model_id: "Dimmer", manufacturer_name: "Shelly" },
        #{ model_id: "Dimmer US", manufacturer_name: "Shelly" },
    ],
    model: "S4DM-0A101WWL",
    vendor: "Shelly",
    description: "Dimmer Gen4",
    version: "0.0.1",
    from_zigbee: [shelly::fz_switch_inputs_scene_events()],
    exposes: [
        e::action([
            "input_1_single", "input_1_double", "input_1_triple", "input_1_hold",
            "input_2_single", "input_2_double", "input_2_triple", "input_2_hold",
        ]),
    ],
    extend: [
        shelly::device_endpoints(#{ sw1: 2, sw2: 3 }),
        light(#{ configure_reporting: true }),
        electricity_meter(),
        shelly::custom_clusters(),
        shelly::wifi_setup(),
        identify(),
    ],
    configure: [
        zcl::for_endpoints([2, 3], [zcl::bind("genScenes")]),
    ],
});
