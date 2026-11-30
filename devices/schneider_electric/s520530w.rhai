// Schneider Electric S520530W — Odace connectable relay switch 10A
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "S520530W").

device(#{
    zigbee_model: ["NHPB/SWITCH/1"],
    model: "S520530W",
    vendor: "Schneider Electric",
    description: "Odace connectable relay switch 10A",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false }),
        commands_on_off(),
    ],
});
