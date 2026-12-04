// Shyugj S901D-ZG — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/shyugj.ts, "S901D-ZG").

device(#{
    fingerprint: [
        #{ model_id: "DoorSensor-ZB3.0", manufacturer_name: "Shyugj" },
    ],
    model: "S901D-ZG",
    vendor: "Shyugj",
    description: "Door sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
