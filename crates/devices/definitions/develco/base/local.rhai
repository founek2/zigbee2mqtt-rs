// Converters local to herdsman's src/devices/develco.ts (`develco.fz.*_emizb132` of lib/develco.ts
// used by one definition). Scripts use them with `import "local";` as
// `local::fz_metering_emizb132()`.

// develco.fz.metering_emizb132: energy and produced energy with the fixed factor 1 / 1000; a
// currentSummDelivered of 0 or 0xffffffffffff drops the message
fn fz_metering_emizb132() {
    #{
        cluster: "seMetering",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if already_processed(msg, meta) {
                return ();
            }
            let factor = 1.0 / 1000.0;
            let payload = #{};
            if "currentSummDelivered" in msg.data {
                let value = msg.data.currentSummDelivered;
                if value == 0 || value == 0xffffffffffff {
                    return ();
                }
                payload[postfix_with_endpoint_name("energy", msg, meta)] = value * factor;
            }
            if "currentSummReceived" in msg.data {
                let value = msg.data.currentSummReceived;
                payload[postfix_with_endpoint_name("produced_energy", msg, meta)] = value * factor;
            }
            payload
        }
    }
}

// develco.fz.electrical_measurement_emizb132: fz.electrical_measurement with the currents scaled
// by the cached acCurrentDivisor over the divisor of the `interface_mode` state
fn fz_electrical_measurement_emizb132() {
    #{
        cluster: "haElectricalMeasurement",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            let result = fz::electrical_measurement().convert(msg, meta);
            if type_of(result) != "map" {
                return result;
            }
            // `interfaceModeLookup[meta.state?.interface_mode || "norwegian_han"]?.acCurrentDivisor || 10`
            let divisors = #{ norwegian_han: 10, norwegian_han_extra_load: 10, aidon_meter: 10,
                              kaifa_and_kamstrup: 1000 };
            let mode = meta.state.interface_mode;
            let divisor = if type_of(mode) == "string" { divisors[mode] ?? 10 } else { 10 };
            let cluster_divisor = cluster_attribute_value(msg, "haElectricalMeasurement", "acCurrentDivisor");
            for key in ["current", "current_phase_b", "current_phase_c"] {
                if key in result {
                    // NaN (published as null) without a cached divisor
                    result[key] = if cluster_divisor == () { () } else { result[key] * cluster_divisor / divisor.to_float() };
                }
            }
            result
        }
    }
}

// manufacturerOptions of src/devices/develco.ts (`Zcl.ManufacturerCode.DEVELCO`); a function, as
// a module's constants aren't visible in a script's closures
fn develco() { #{ manufacturer_code: 0x1015 } }

fn develco(endpoint) { #{ manufacturer_code: 0x1015, endpoint: endpoint } }

// develcoLedControlMap (MOSZB-1xx `ledControl`, a bitmap8)
const LED_CONTROL = [["0", "off"], ["1", "fault_only"], ["2", "motion_only"], ["255", "both"]];

// `Number(device?.softwareBuildID?.split(".")[0]) >= major`: false without a version
fn firmware_at_least(sw_build_id, major) {
    if sw_build_id == () { return false; }
    js_number(sw_build_id.split(".")[0]) >= major
}

// develco.fz.led_control
fn fz_led_control() {
    #{ cluster: "genBasic", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let value = msg.data.develcoLedControl;
        if value == () { return #{}; }
        #{ led_control: get_from_lookup(value, global::LED_CONTROL) }
    } }
}

// develco.tz.led_control: `utils.getKey(develcoLedControlMap, value, value, Number)`
fn tz_led_control() {
    #{ key: ["led_control"],
       convert_set: |key, value, meta| {
           let led_control = value;
           for pair in global::LED_CONTROL { if pair[1] == value { led_control = parse_int(pair[0]); } }
           #{ actions: [zcl::write("genBasic", [["develcoLedControl", led_control]], develco())], state: #{ led_control: value } }
       },
       convert_get: |key, meta| [zcl::read("genBasic", ["develcoLedControl"], develco())] }
}

// develco.fz.ias_occupancy_timeout
fn fz_occupancy_timeout() {
    #{ cluster: "ssIasZone", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let value = msg.data.develcoAlarmOffDelay;
        if value == () { return #{}; }
        #{ occupancy_timeout: value }
    } }
}

// develco.tz.ias_occupancy_timeout: at least 5 s
fn tz_occupancy_timeout() {
    #{ key: ["occupancy_timeout"],
       convert_set: |key, value, meta| {
           let timeout = to_number(value, "occupancy_timeout");
           if timeout < 5 {
               log_warning(`Minimum occupancy_timeout is 5, using 5 instead of ${js_string(timeout)}!`);
               timeout = 5;
           }
           #{ actions: [zcl::write("ssIasZone", [["develcoAlarmOffDelay", timeout]], develco())], state: #{ occupancy_timeout: timeout } }
       },
       convert_get: |key, meta| [zcl::read("ssIasZone", ["develcoAlarmOffDelay"], develco())] }
}

fn occupancy_timeout_expose() {
    e::numeric("occupancy_timeout", access::ALL).with_unit("s").with_value_min(5).with_value_max(65535)
}

fn led_control_expose() {
    e::enum_("led_control", access::ALL, ["off", "fault_only", "motion_only", "both"]).with_description("Control LED indicator usage.")
}

// The squawk of the sirens (an extend in src/devices/develco.ts: `e.squawk()`, `tz.squawk`)
fn squawk() {
    extend(#{
        exposes: [e::composite("squawk", "squawk", access::SET).with_feature(e::enum_("state", access::SET, ["system_is_armed", "system_is_disarmed"]).with_description("Set Squawk state")).with_feature(e::enum_("level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Sound level")).with_feature(e::binary("strobe", access::SET, true, false).with_description("Turn on/off the strobe (light) for Squawk"))],
        to_zigbee: [tz::squawk()],
    })
}

// develcoModernExtend.ledControl() (lib/develco.ts): REXZB-111's two LED indications
fn led_indications() {
    extend(#{
        exposes: [e::composite("led_control", "led_control", access::ALL)
            .with_feature(e::binary("indicate_faults", access::ALL, true, false).with_description("Enable/disable LED indication for faults (e.g., lost connection to gateway)"))
            .with_feature(e::binary("indicate_mains_power", access::ALL, true, false).with_description("Enable/disable green LED indication for mains power status"))],
        from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if !("develcoLedControl" in msg.data) { return (); }
            let value = msg.data.develcoLedControl;
            #{ led_control: #{ indicate_faults: (value & 1) > 0, indicate_mains_power: (value & 2) > 0 } }
        } }],
        to_zigbee: [#{ key: ["led_control"],
            convert_set: |key, value, meta| {
                let state = meta.state.led_control ?? #{ indicate_faults: false, indicate_mains_power: false };
                state += value;
                let bitmap = 0;
                if js_truthy(state.indicate_faults) { bitmap = bitmap | 1; }
                if js_truthy(state.indicate_mains_power) { bitmap = bitmap | 2; }
                #{ actions: [zcl::write("genBasic", [["develcoLedControl", bitmap]], develco())], state: #{ led_control: state } }
            },
            convert_get: |key, meta| [zcl::read("genBasic", ["develcoLedControl"], develco())] }],
        configure: [zcl::on_first_endpoint_with("genBasic", [zcl::optional(zcl::read("genBasic", ["develcoLedControl"], develco()))])],
    })
}

// develcoModernExtend.txPower()
fn tx_power() {
    extend(#{
        exposes: [e::enum_("tx_power", access::ALL, ["CE", "FCC"]).with_description("TX power mode for regulatory compliance (CE or FCC). Requires device rejoin to apply.")],
        from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if !("develcoTxPower" in msg.data) { return (); }
            #{ tx_power: if msg.data.develcoTxPower == 0 { "CE" } else { "FCC" } }
        } }],
        to_zigbee: [#{ key: ["tx_power"],
            convert_set: |key, value, meta| #{
                actions: [zcl::write("genBasic", [["develcoTxPower", if value == "CE" { 0 } else { 1 }]], develco())],
                state: #{ tx_power: value } },
            convert_get: |key, meta| [zcl::read("genBasic", ["develcoTxPower"], develco())] }],
        configure: [zcl::on_first_endpoint_with("genBasic", [zcl::optional(zcl::read("genBasic", ["develcoTxPower"], develco()))])],
    })
}

// develcoModernExtend.zoneStatusInterval()
fn zone_status_interval() {
    extend(#{
        exposes: [e::numeric("zone_status_interval", access::ALL).with_unit("s").with_value_min(0).with_value_max(65535).with_description("Heartbeat interval in seconds. Controls the periodic interval between ZoneStatusChange commands (default 300s)")],
        from_zigbee: [#{ cluster: "ssIasZone", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if !("develcoZoneStatusInterval" in msg.data) { return (); }
            #{ zone_status_interval: msg.data.develcoZoneStatusInterval }
        } }],
        to_zigbee: [#{ key: ["zone_status_interval"],
            convert_set: |key, value, meta| #{
                actions: [zcl::write("ssIasZone", [["develcoZoneStatusInterval", value]], develco())],
                state: #{ zone_status_interval: value } },
            convert_get: |key, meta| [zcl::read("ssIasZone", ["develcoZoneStatusInterval"], develco())] }],
        configure: [zcl::on_first_endpoint_with("ssIasZone", [zcl::optional(zcl::read("ssIasZone", ["develcoZoneStatusInterval"], develco()))])],
    })
}

// develcoModernExtend.acConnected(): bit 7 of the zone status is "mains power lost"
fn ac_connected() {
    extend(#{
        exposes: [e::binary("ac_connected", access::STATE, true, false).with_description("Indicates whether the device is connected to AC mains power").with_category("diagnostic")],
        from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification", "attributeReport", "readResponse"], convert: |msg, meta| {
            let zone_status = if "zonestatus" in msg.data { msg.data.zonestatus } else { msg.data.zoneStatus };
            if zone_status == () { return (); }
            #{ ac_connected: (zone_status & (1 << 7)) == 0 }
        } }],
        configure: [zcl::on_first_endpoint_with("ssIasZone", [zcl::optional(zcl::read("ssIasZone", ["zoneStatus"]))])],
    })
}
