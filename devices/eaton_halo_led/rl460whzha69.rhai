// Eaton/Halo LED RL460WHZHA69 — Wireless Controlled LED retrofit downlight
// Port of the zigbee-herdsman-converters definition (src/devices/eatonhalo_led.ts, "RL460WHZHA69").

device(#{
    zigbee_model: ["Halo_RL5601"],
    model: "RL460WHZHA69",
    vendor: "Eaton/Halo LED",
    description: "Wireless Controlled LED retrofit downlight",

    extend: [
        light(#{ color_temp: #{ range: [200, 370] } }),
    ],
});
