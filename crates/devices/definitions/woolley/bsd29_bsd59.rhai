// Woolley BSD29/BSD59 — Zigbee 3.0 smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/woolley.ts, "BSD29/BSD59").
// Its reads of `genTime` get no answer from the start, where zigbee2mqtt installs that on its
// `start` event: it answers a plug that joined after it started until it restarts.

device(#{
    zigbee_model: ["CK-BL702-SWP-01(7020)"],
    model: "BSD29/BSD59",
    vendor: "Woolley",
    description: "Zigbee 3.0 smart plug",

    exposes: [
        e::power(),
        e::current(),
        e::voltage(),
        e::switch_(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [
        fz::on_off_skip_duplicate_transaction(),
                // the measurements of the manufacturer cluster 0xFC11, in thousandths
                #{ cluster: "64529", types: ["attributeReport", "readResponse"],
                   convert: |msg, meta| {
                       if already_processed(msg, meta) { return (); }
                       let payload = #{};
                       for entry in [["28678", "power"], ["28677", "voltage"], ["28676", "current"]] {
                           let value = msg.data[entry[0]];
                           if value != () { payload[entry[1]] = value / 1000.0; }
                       }
                       payload
                   } },
        fz::power_on_behavior(),
    ],
    to_zigbee: [tz::on_off(), tz::power_on_behavior()],

    extend: [
                // the plug keeps asking for the time (https://github.com/Koenkk/zigbee2mqtt/issues/29673)
                ignore_read_requests("genTime"),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
