// Converters (`fzLocal`) and modern extends (`heimanExtend`, `heimanRawData`) local to herdsman's
// src/devices/heiman.ts that several definitions share. Scripts use them with `import "local";`
// as `local::fz_heiman_doorbell_button()`, `local::sensor_fault_state()`, ...

// fzLocal.heiman_doorbell_button: `pressed` for zone status 32768 / 32772, tamper (bit 2) and
// battery low (bit 3)
fn fz_heiman_doorbell_button() {
    #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
       convert: |msg, meta| {
           if already_processed(msg, meta) { return (); }
           let z = msg.data.zonestatus;
           let result = #{ tamper: (z & (1 << 2)) > 0, battery_low: (z & (1 << 3)) > 0 };
           if z == 32768 || z == 32772 { result.action = "pressed"; }
           result
       } }
}

// Modern extends of herdsman's `heimanExtend` (src/devices/heiman.ts) on the custom cluster
// heimanClusterSpecial, which each definition adds with `custom_cluster(..)`.

// Names of the bits set in `value`, joined with " | ", or "normal" when none is set
fn active_bits(value, names) {
    let active = [];
    for i in 0..names.len() {
        if (value & (1 << i)) != 0 { active.push(names[i]); }
    }
    if active.is_empty() { "normal" } else { active.reduce(|sum, v| if sum == () { v } else { sum + " | " + v }) }
}

// A bitmap attribute published as the names of its set bits (read only)
fn bitmap_state(name, attribute, names, description) {
    extend(#{
        exposes: [e::text(name, access::STATE_GET).with_description(description)],
        from_zigbee: [#{ cluster: "heimanClusterSpecial", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data[attribute];
                if v == () { return (); }
                let result = #{};
                result[name] = active_bits(v, names);
                result
            } }],
        to_zigbee: [#{ key: [name], convert_get: |key, meta| [zcl::read("heimanClusterSpecial", [attribute])] }],
    })
}

// A uint8 attribute published as a boolean; writable (1 / 0) unless `writable` is false
fn boolean_attribute(name, attribute, writable, description) {
    let access = if writable { access::ALL } else { access::STATE_GET };
    let tz = #{ key: [name], convert_get: |key, meta| [zcl::read("heimanClusterSpecial", [attribute])] };
    if writable {
        tz.convert_set = |key, value, meta| [zcl::write("heimanClusterSpecial", attribute, "uint8", if value { 1 } else { 0 })];
    }
    extend(#{
        exposes: [e::binary(name, access, true, false).with_description(description)],
        from_zigbee: [#{ cluster: "heimanClusterSpecial", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data[attribute];
                if v == () { return (); }
                let result = #{};
                result[name] = v != 0;
                result
            } }],
        to_zigbee: [tz],
    })
}

// heimanExtend.heimanClusterSensorFaultState
fn sensor_fault_state() {
    bitmap_state("fault_state", "sensorFaultState",
        ["fault", "open_circuit_fault", "short_circuit_fault", "pollution_fault"],
        "Device fault status (normal or fault types).")
}

// heimanExtend.heimanClusterDeviceMuteState
fn device_mute_state() {
    bitmap_state("muted", "deviceMuteState",
        ["muted", "alarm_muted", "fault_muted", "low_battery_muted", "endoflife_muted", "warning_muted"],
        "Device mute status (normal or mute types).")
}

// heimanExtend.heimanClusterIndicatorLight
fn indicator_light(name) {
    boolean_attribute(name, "indicatorLightLevelControlOf1", true, "Enable/disable the indicator on product")
}
fn indicator_light() { indicator_light("heartbeat_indicator") }

// heimanExtend.heimanClusterSensorInterconnectable
fn sensor_interconnectable() {
    boolean_attribute("interconnectable", "interconnectable", false, "used for interconnection automation.")
}

// heimanExtend.heimanClusterSensorMutable
fn sensor_mutable() {
    boolean_attribute("temporary_mute", "deviceMuteControl", true, "Silence the alarm temporarily")
}

// heimanExtend.iasZoneInitiateTestMode
fn ias_zone_initiate_test_mode() {
    extend(#{
        exposes: [e::enum_("trigger_selftest", access::SET, ["test"]).with_description("Trigger alarm self-check.")],
        to_zigbee: [#{ key: ["trigger_selftest"],
            convert_set: |key, value, meta| {
                let state = #{};
                state[key] = value;
                #{ actions: [zcl::command("ssIasZone", "initTestMode", #{ testModeDuration: 1, currentZoneSensitivityLevel: 1 })], state: state }
            } }],
    })
}

// heimanExtend.iasWarningDeviceMute: a silent warning of 600 s
fn ias_warning_device_mute() {
    extend(#{
        exposes: [e::enum_("temporary_mute", access::SET, ["mute"]).with_description("Silence the alarm temporarily")],
        to_zigbee: [#{ key: ["temporary_mute"],
            convert_set: |key, value, meta| [zcl::command("ssIasWd", "startWarning",
                #{ startwarninginfo: 0, warningduration: 600, strobedutycycle: 0, strobelevel: 0 })] }],
    })
}

// heimanRawData: unparsed genBasic frames as hexadecimal
fn raw_data() {
    extend(#{
        exposes: [e::text("secure", access::STATE).with_description("Unparsed raw Zigbee message in hexadecimal")],
        from_zigbee: [#{ cluster: "genBasic", types: ["raw"],
            convert: |msg, meta| {
                let hex = "";
                for b in msg.data.raw { if b < 16 { hex += "0"; } hex += b.to_hex(); }
                #{ secure: hex }
            } }],
    })
}

// fzLocal.heimanClusterSpecialfz
fn fz_heiman_cluster_special() {
    #{ cluster: "heimanClusterSpecial", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let server = ["unconfigurated", "unconnected", "connected", "api1_timeout"];
           let wifi = ["unconfigurated", "unconnected", "connected", "connection_timeout"];
           let lookups = [
               ["deviceCascadeState", "siren_for_automation_only", ["stop", "smoke_siren", "co_siren"]],
               ["smokeChamberContaminationLevel", "chamber_contamination", ["normal", "light_contamination", "medium_contamination", "critical_contamination"]],
               ["interconnectable", "link_available", ["inactive", "smoke_active", "co_active", "heat_active"]],
               ["serverStatus", "server_status", server],
               ["serverCandidateStatus", "server_candidate_status", server],
               ["wifiStatus", "wifi_status", wifi],
               ["wifiCandidateStatus", "wifi_candidate_status", wifi],
           ];
           let d = msg.data;
           let result = #{};
           if d.smokeConcentrationLevel != () {
               // `(v / 100).toFixed(2)`; the attribute is a uint8, so integer arithmetic is exact
               let v = d.smokeConcentrationLevel;
               result.smoke_level = if type_of(v) == "i64" {
                   let cents = v % 100;
                   `${v / 100}.${if cents < 10 { "0" } else { "" }}${cents}`
               } else { "0.00" };
           }
           if d.temperatureOffset != () { result.temperature_offset = d.temperatureOffset; }
           if d.humidityOffset != () { result.humidity_offset = d.humidityOffset; }
           for l in lookups {
               let v = d[l[0]];
               if v == () { continue; }
               let name = if type_of(v) == "i64" && v >= 0 && v < l[2].len() { l[2][v] } else { () };
               if name != () { result[l[1]] = name; }
           }
           if d.smokeConcentationUnit != () { result.smoke_unit = if d.smokeConcentationUnit != 0 { "%ft OBS" } else { "dB/m" }; }
           if d.reportedPackages != () { result.reported_packages = d.reportedPackages; }
           if d.rejoinedCount != () { result.rejoin_count = d.rejoinedCount; }
           if d.rebootedCount != () { result.reboot_count = d.rebootedCount; }
           result
       } }
}
