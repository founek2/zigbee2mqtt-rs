// Pulsar LLC LPC-V1 — Leak protection controller
// Port of the zigbee-herdsman-converters definition (src/devices/pulsar.ts, "LPC-V1").

device(#{
    zigbee_model: ["LPC-V1"],
    model: "LPC-V1",
    vendor: "Pulsar LLC",
    description: "Leak protection controller",

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
        device_endpoints(#{ endpoints: [["2", 2], ["3", 3], ["4", 4], ["5", 5]] }),
        on_off(#{ endpoint_names: ["2", "3", "4", "5"], power_on_behavior: false }),
    ],
});
