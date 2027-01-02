// Sinopé MC3100ZB — Multi controller (two relays, two inputs, temperature, humidity)
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/sinope/switch.py
// (SinopeTechnologiesMultiController, zha-quirks 2.6.0): endpoints 1 and 2 each have a relay
// (genOnOff), an input (genBinaryInput) and a temperature; endpoint 1 also humidity and the
// battery. Sinopé's manufacturer cluster (0xff01), which the quirk shares with Sinopé's valves, is
// left out: which of its attributes this device has isn't known.

device(#{
    zigbee_model: ["MC3100ZB"],
    model: "MC3100ZB",
    vendor: "Sinopé",
    description: "Multi controller (two relays, two inputs, temperature, humidity)",
    multi_endpoint: true,

    exposes: [
        e::temperature().with_endpoint("l1"),
        e::temperature().with_endpoint("l2"),
    ],

    from_zigbee: [fz::temperature()],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["l1", "l2"] }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", description: "State of input 1", access: "STATE_GET", endpoint_name: "l1", value_on: ["ON", 1], value_off: ["OFF", 0], reporting: #{ min: 0, max: "1_HOUR", change: () } }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", description: "State of input 2", access: "STATE_GET", endpoint_name: "l2", value_on: ["ON", 1], value_off: ["OFF", 0], reporting: #{ min: 0, max: "1_HOUR", change: () } }),
        humidity(),
        battery(),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 2 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 2 }),
    ],
});
