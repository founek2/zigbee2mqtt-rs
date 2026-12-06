// Schneider Electric MUR36014 — Mureva EVlink Smart socket outlet
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "MUR36014").

device(#{
    zigbee_model: ["EVSCKT/OUTLET/1"],
    model: "MUR36014",
    vendor: "Schneider Electric",
    description: "Mureva EVlink Smart socket outlet",
    ota: true,

    extend: [
        custom_cluster("manuSpecificSchneiderFanSwitchConfiguration", 64516, #{ "ledIndication": #{ id: 2, type: 32, manufacturer_code: 4190 }, "ledOrientation": #{ id: 96, type: 32, manufacturer_code: 4190 } }, #{ manufacturer_code: 4190 }),
        on_off(),
        electricity_meter(#{ voltage: #{ multiplier: 1, divisor: 1 }, power: #{ cluster: "metering" } }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["default", 1], ["temporary", 5]], cluster: "manuSpecificSchneiderFanSwitchConfiguration", attribute: "ledIndication", description: "Set indicator mode" }),
    ],
});
