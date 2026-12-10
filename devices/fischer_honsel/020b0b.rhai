// Fischer & Honsel 020B0B — LED Tischleuchte Beta Zig
// Port of the zigbee-herdsman-converters definition (src/devices/seastar_intelligence.ts, "020B0B").

device(#{
    zigbee_model: ["020B0B"],
    model: "020B0B",
    vendor: "Fischer & Honsel",
    description: "LED Tischleuchte Beta Zig",
    endpoints: |device| {
        // the first endpoint with genOnOff (https://github.com/Koenkk/zigbee-herdsman-converters/issues/5463)
        let on_off = device.endpoints.filter(|e| 6 in e.input_clusters);
        #{ "default": if on_off.is_empty() { 1 } else { on_off[0].id } }
    },

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
    ],
});
