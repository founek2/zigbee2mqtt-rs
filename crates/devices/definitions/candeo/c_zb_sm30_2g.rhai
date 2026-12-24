// Candeo C-ZB-SM30-2G — Smart 2 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-SM30-2G").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-SM30-2G", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-SM30-2G",
    vendor: "Candeo",
    description: "Smart 2 gang switch module",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["e3", 3]], multi_endpoint_skip: ["power", "current", "voltage", "energy"] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["l1", "l2"] }),
        electricity_meter(#{ power: #{ min: 5, max: 300, change: 10 }, voltage: #{ min: 5, max: 600, change: 500 }, current: #{ min: 5, max: 900, change: 10 }, energy: #{ min: 5, max: 1800, change: 50 } }),
    ],
    exposes: [
        e::power_on_behavior(["off", "on", "previous"]).with_endpoint("l1"),
        e::power_on_behavior(["off", "on", "previous"]).with_endpoint("l2"),
    ],
    from_zigbee: [fz::power_on_behavior()],
    to_zigbee: [tz::power_on_behavior()],
    // `m.setupAttributes(device, coordinatorEndpoint, "genOnOff", [{attribute: "startUpOnOff", ..}],
    // false)`: only a read on every endpoint with genOnOff, a failure ignored
    configure: [zcl::setup_reporting(#{ cluster: "genOnOff", attribute: "startUpOnOff", access: "GET" })],
});
