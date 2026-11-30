// OSRAM AC03641 — LIGHTIFY LED Classic A60 clear
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC03641").

device(#{
    zigbee_model: ["Classic A60 W clear - LIGHTIFY"],
    model: "AC03641",
    vendor: "OSRAM",
    description: "LIGHTIFY LED Classic A60 clear",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
