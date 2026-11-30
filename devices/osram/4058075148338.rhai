// OSRAM 4058075148338 — LIGHTIFY LED PAR16 50 GU10 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4058075148338").

device(#{
    zigbee_model: ["PAR16 TW Z3"],
    model: "4058075148338",
    vendor: "OSRAM",
    description: "LIGHTIFY LED PAR16 50 GU10 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
