// L&S Lighting A319463 — Home base
// Port of the zigbee-herdsman-converters definition (src/devices/ls.ts, "A319463").
// One light per endpoint (`l<id>`), but for the Green Power endpoint 242; the converters and
// configure are those of `m.light`.

// `e.light_brightness_colortemp_colorxy([153, 454])`
fn light_expose() { e::light().with_brightness().with_color_temp([153, 454]).with_color_temp_startup([153, 454]).with_color(["xy"]) }

fn light_endpoints(device) { (device.endpoints ?? []).filter(|ep| ep.id != 242) }

device(#{
    zigbee_model: ["Emotion"],
    model: "A319463",
    vendor: "L&S Lighting",
    description: "Home base",
    multi_endpoint: true,
    endpoints: |device| {
        let names = #{};
        for ep in light_endpoints(device) { names[`l${ep.id}`] = ep.id; }
        names
    },

    exposes: |device, options| {
        if is_dummy_device(device) { return [light_expose()]; }
        light_endpoints(device).map(|ep| light_expose().with_endpoint(`l${ep.id}`))
    },

    extend: [
        without_exposes(light(#{ color_temp: #{ range: [153, 454] }, color: true })),
    ],
});
