// OSRAM 4058075816794 — Smart+ Ceiling TW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4058075816794").

device(#{
    zigbee_model: ["Ceiling TW OSRAM"],
    model: "4058075816794",
    vendor: "OSRAM",
    description: "Smart+ Ceiling TW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
