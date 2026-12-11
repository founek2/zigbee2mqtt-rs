// Legrand ZLGP17/ZLGP18 — Wireless and batteryless (double) lighting control (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts).
import "green_power";

device(#{
    fingerprint: [#{ model_id: "GreenPower_2", ieee_addr: "^0x00000000005.....$" }],
    model: "ZLGP17/ZLGP18",
    vendor: "Legrand",
    description: "Wireless and batteryless (double) lighting control",
    ota: true,
    from_zigbee: [green_power::converter()],
    exposes: [e::action(["press_once", "press_twice"])],
});
