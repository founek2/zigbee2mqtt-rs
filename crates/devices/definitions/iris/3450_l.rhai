// Iris 3450-L — Smart fob
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "3450-L").
// A check-in or an `on` command means presence (`fz.checkin_presence`): `presence: false`
// follows after `presence_timeout` seconds (100 by default), restarted by the next one of the
// same endpoint. The fob checks in every 90 s, 10 s before the default timeout.

// Node's `setTimeout` delay: 1 ms when it is not a number from 1 to 2^31 - 1
fn timeout_ms(ms) { if ms >= 1.0 && ms <= 2147483647.0 { ms.to_int() } else { 1 } }

// `fz.checkin_presence`, the payload and the timer it (re)starts
fn presence_timer(msg, meta) {
    let option = (meta.options ?? #{}).presence_timeout;
    let timeout = if option != () { js_number(option) } else { 100.0 };
    let key = `presence_${msg.endpoint}`;
    [
        zcl::cancel_timers(key),
        zcl::timer(key, timeout_ms(timeout * 1000.0), zcl::publish_state(#{ presence: false })),
    ]
}

fn presence_timeout_option() {
    e::numeric("presence_timeout", access::SET).with_value_min(0)
        .with_description("Time in seconds after which presence is cleared after detecting it (default 100 seconds).")
}

device(#{
    zigbee_model: ["3450-L", "3450-L2", "3450-Geu"],
    model: "3450-L",
    vendor: "Iris",
    description: "Smart fob",
    multi_endpoint: true,

    exposes: [
        e::action(["on_1", "off_1", "on_2", "off_2", "on_3", "off_3", "on_4", "off_4"]),
        e::battery(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
    ],

    from_zigbee: [
        // fzLocal.command_on_presence: a check-in, then `fz.command_on`
        #{ cluster: "genOnOff", types: ["commandOn"],
           convert: |msg, meta| {
               let payload = #{ presence: true };
               let on = fz::command_on().convert(msg, meta);
               if on != () { payload += on; }
               payload
           } },
        fz::command_off(),
        fz::battery(#{ voltage_to_percentage: "3V_2100" }),
        #{ cluster: "genPollCtrl", types: ["commandCheckin"], options: [presence_timeout_option()],
           convert: |msg, meta| #{ presence: true } },
    ],

    responders: [
        #{ cluster: "genOnOff", types: ["commandOn"], respond: |msg, meta| presence_timer(msg, meta) },
        #{ cluster: "genPollCtrl", types: ["commandCheckin"], respond: |msg, meta| presence_timer(msg, meta) },
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genPollCtrl", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::write("genPollCtrl", [["checkinInterval", (100 - 10) * 4]], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
