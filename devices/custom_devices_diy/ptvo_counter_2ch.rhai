// Custom devices (DiY) ptvo_counter_2ch — 2 channel counter
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "ptvo_counter_2ch").

import "local";

device(#{
    zigbee_model: ["ptvo_counter_2ch"],
    model: "ptvo_counter_2ch",
    vendor: "Custom devices (DiY)",
    description: "2 channel counter",
    endpoints: #{ l3: 3, l5: 5, l6: 6 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::numeric("l3", access::ALL).with_description("Counter 1 value. Write zero or positive value to set a counter value. Write a negative value to set a wakeup interval in minutes").with_value_min(-999999999).with_value_max(999999999),
        e::numeric("l5", access::ALL).with_description("Counter 2 value. Write zero or positive value to set a counter value. Write a negative value to set a wakeup interval in minutes").with_value_min(-999999999).with_value_max(999999999),
        e::switch_().with_endpoint("l6"),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::battery(), local::fz_ptvo_analog_input(), fz::on_off()],
    to_zigbee: [local::tz_ptvo_switch_trigger(), local::tz_ptvo_analog_input(), tz::on_off()],
});
