// Ecolink 4655BC0-R — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ecolink.ts, "4655BC0-R").

device(#{
    zigbee_model: ["4655BC0-R"],
    model: "4655BC0-R",
    vendor: "Ecolink",
    description: "Contact sensor",

    exposes: [
        e::temperature(),
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_contact_alarm_1()],

    extend: [
        battery(#{ voltage_to_percentage: #{ min: 2100, max: 3000 }, voltage: true, percentage_reporting: false, voltage_reporting: true }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
    ],
});
