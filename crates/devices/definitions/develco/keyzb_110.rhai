// Develco KEYZB-110 — Keypad
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "KEYZB-110").
// fz.ignore_iaszone_attreport / ignore_iasace_commandgetpanelstatus only skip herdsman's "no
// converter" log and are left out.

device(#{
    zigbee_model: ["KEPZB-110"],
    model: "KEYZB-110",
    vendor: "Develco",
    description: "Keypad",
    white_label: [
        #{ vendor: "Frient", model: "KEPZB-110" },
    ],
    ota: true,
    endpoints: #{ "default": 44 },

    exposes: [
        e::battery_low(),
        e::tamper(),
        e::text("action_code", access::STATE).with_description("Pin code introduced."),
        e::numeric("action_transaction", access::STATE).with_description("Last action transaction number."),
        e::text("action_zone", access::STATE).with_description("Alarm zone. Default value 23"),
        e::action(["disarm", "arm_day_zones", "arm_night_zones", "arm_all_zones", "exit_delay", "emergency"]),
    ],

    from_zigbee: [
        fz::command_arm_with_transaction(),
        fz::command_emergency(),
        fz::ias_no_alarm(),
    ],
    to_zigbee: [
        // develco.tz.arm_mode: tz.arm_mode with an audible notification by default
        #{ key: ["arm_mode"], convert_set: |key, value, meta| {
            assert_object(value, key);
            let value = value;
            if value.audiblenotif == () { value.audiblenotif = 1; }
            tz::arm_mode().convert_set(key, value, meta)
        } },
    ],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        battery(#{ voltage_to_percentage: #{ min: 3000, max: 4200 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
        ias_get_panel_status_response(#{ audiblenotif: 1 }),
    ],

    configure: [
        zcl::bind("ssIasZone", #{ endpoint: 44 }),
        zcl::bind("ssIasAce", #{ endpoint: 44 }),
        zcl::bind("genIdentify", #{ endpoint: 44 }),
    ],
});
