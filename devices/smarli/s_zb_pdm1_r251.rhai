// smarli. S-ZB-PDM1-R251 — phase dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/smarli.ts, "S-ZB-PDM1-R251").

device(#{
    zigbee_model: ["S-ZB-PDM1-R251"],
    model: "S-ZB-PDM1-R251",
    vendor: "smarli.",
    description: "phase dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::external_switch_type(),
        sunricher::minimum_pwm(),
    ],
});
