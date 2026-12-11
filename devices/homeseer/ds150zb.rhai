// HomeSeer DS150ZB — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/homeseer.ts, "DS150ZB").

device(#{
    zigbee_model: ["DS150ZB"],
    model: "DS150ZB",
    vendor: "HomeSeer",
    description: "Door sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low"] }),
    ],

    configure: [
        zcl::unbind_if_bound("genPollCtrl", #{ endpoint: 1 }),
    ],
});
