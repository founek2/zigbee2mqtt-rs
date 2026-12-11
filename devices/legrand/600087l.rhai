// Legrand 600087L — Wireless and batteryless blind control switch (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts).
import "green_power";

device(#{
    fingerprint: [#{ model_id: "GreenPower_3", ieee_addr: "^0x00000000005.....$" }],
    model: "600087L",
    vendor: "Legrand",
    description: "Wireless and batteryless blind control switch",
    ota: true,
    from_zigbee: [green_power::converter()],
    exposes: [e::action(["stop", "up", "down"])],
});
