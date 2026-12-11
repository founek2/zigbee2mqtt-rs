// Sunricher 50208702 — LED dimmable driver
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "50208702").

device(#{
    zigbee_model: ["HK-DIM"],
    model: "50208702",
    vendor: "Sunricher",
    description: "LED dimmable driver",
    white_label: [
        #{ vendor: "Yphix", model: "50208702" },
    ],

    exposes: [
        e::enum_("model", access::SET, ["HK-DIM", "ZG9030A-MW"]).with_description("Model of the device"),
    ],
    to_zigbee: [sunricher::tz_set_model()],

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
