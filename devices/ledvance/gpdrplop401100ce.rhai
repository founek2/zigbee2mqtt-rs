// LEDVANCE GPDRPLOP401100CE — Panel TW LED 625 UGR19
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "GPDRPLOP401100CE").

device(#{
    zigbee_model: ["Panel TW 620 UGR19"],
    model: "GPDRPLOP401100CE",
    vendor: "LEDVANCE",
    description: "Panel TW LED 625 UGR19",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
