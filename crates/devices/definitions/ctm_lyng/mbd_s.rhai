// CTM Lyng MBD-S — MBD-S, motion detector with 16A relay
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "MBD-S").

import "local";

device(#{
    zigbee_model: ["MBD-S"],
    model: "MBD-S",
    vendor: "CTM Lyng",
    description: "MBD-S, motion detector with 16A relay",
    disable_default_response: true,
    ota: true,

    exposes: [
        e::switch_(),
        e::occupancy(),
        e::binary("device_enabled", access::ALL, "ON", "OFF").with_description("Turn the device on or off"),
    ],

    from_zigbee: [
        fz::occupancy(),
        local::fz_device_enabled("onOff"),
        local::fz_relay_state(),
    ],
    to_zigbee: [
        local::tz_mbd_device_enabled(),
        local::tz_relay_state(),
    ],

    extend: [
        custom_cluster("genOnOff", 6, #{ "deviceMode": #{ id: 8704, type: 32 }, "deviceEnabled": #{ id: 8705, type: 16 }, "childLock": #{ id: 8706, type: 16 }, "currentFlag": #{ id: 20480, type: 32, manufacturer_code: 4919 }, "relayState": #{ id: 20481, type: 16, manufacturer_code: 4919 } }),
        illuminance(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::read("msOccupancySensing", ["occupancy"], #{ endpoint: 1 }),
        reporting::occupancy(#{ endpoint: 1 }),
        zcl::read("genOnOff", ["relayState"], #{ manufacturer_code: 4919, endpoint: 1 }),
        zcl::report("genOnOff", "relayState", 1, 3600, 0, #{ manufacturer_code: 0x1337, endpoint: 1 }),
    ],
});
