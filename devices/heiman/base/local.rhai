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

// heimanExtend.heimanClusterRadar
fn radar_cluster() {
    custom_cluster("heimanClusterRadar", 0xfc8b, #{
        enableIndicator: #{ id: 0xf001, type: "uint8", write: true },
        sensitivity: #{ id: 0xf002, type: "uint8", write: true },
        enableSubRegionIsolation: #{ id: 0xf006, type: "uint8", write: true },
        installationMethod: #{ id: 0xf007, type: "uint8", write: true },
        cellMountedTable: #{ id: 0xf008, type: "octet_str", write: true },
        wallMountedTable: #{ id: 0xf009, type: "octet_str", write: true },
        subRegionIsolationTable: #{ id: 0xf00a, type: "octet_str", write: true },
    }, #{ manufacturer_code: 0x120b, commands: #{}, commands_response: #{} })
}

// An attribute of heimanClusterRadar published by `from` (`()` publishes nothing), written as
// `to` gives it (no write without `to`): the shape of heimanExtend's radar extends
fn radar_attribute(name, attribute, expose, from, to) {
    let tz = #{ key: [name], convert_get: |key, meta| [zcl::read("heimanClusterRadar", [attribute])] };
    if to != () {
        tz.convert_set = |key, value, meta| to.call(value);
    }
    extend(#{
        exposes: [expose],
        from_zigbee: [#{ cluster: "heimanClusterRadar", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data[attribute];
                if v == () { return (); }
                from.call(v)
            } }],
        to_zigbee: [tz],
    })
}

// heimanExtend.heimanClusterRadarActiveIndicatorExtend / ..SubRegionEnableExtend: `value ? 1 : 0`
fn radar_boolean(name, attribute) {
    radar_attribute(name, attribute,
        e::binary(name, access::ALL, true, false).with_description("active green indicator"),
        |v| { let r = #{}; r[name] = js_truthy(v); r },
        |value| [zcl::write("heimanClusterRadar", attribute, "uint8", if js_truthy(value) { 1 } else { 0 })])
}

fn radar_active_indicator() { radar_boolean("enable_indicator", "enableIndicator") }
fn radar_sub_region_enable() { radar_boolean("enable_sub_region_isolation", "enableSubRegionIsolation") }

// heimanExtend.heimanClusterRadarSensitivityExtend
fn radar_sensitivity() {
    radar_attribute("sensitivity", "sensitivity",
        e::numeric("sensitivity", access::ALL).with_unit("%").with_value_min(0).with_value_max(100)
            .with_description("Sensitivity of the radar sensor in range of 0 ~ 100%"),
        |v| #{ sensitivity: v },
        |value| [zcl::write("heimanClusterRadar", "sensitivity", "uint8", js_number(value))])
}

// A coordinate table of heimanClusterRadar: `count` int16 LE values published joined with ",";
// `/set` takes them as text, checked by `in_range` (`error` when it fails); "" writes nothing
fn radar_table(name, attribute, count, description, example, in_range, error) {
    radar_attribute(name, attribute, e::text(name, access::ALL).with_description(description),
        |v| {
            let result = #{};
            if type_of(v) == "array" && v.len() >= 5 {
                if v.len() != count * 2 {
                    throw `Invalid ${name} data length: expected ${count * 2} bytes, got ${v.len()}.`;
                }
                let values = [];
                for i in 0..count { values.push(js_string(v.read_int16_le(i * 2))); }
                result[name] = values.reduce(|s, x| if s == () { x } else { s + "," + x });
            }
            result
        },
        |value| {
            if value == "" { return []; }
            let c = js_string(value).split(",").map(|v| js_parse_int(v));
            if c.len() != count {
                throw `${name} must be a string with ${count} comma-separated values (e.g., '${example}')`;
            }
            if !in_range.call(c) { throw error; }
            let buffer = buffer::alloc(count * 2);
            for i in 0..count { buffer.write_int16_le(c[i], i * 2); }
            [zcl::write("heimanClusterRadar", attribute, "octet_str", buffer)]
        })
}

// heimanExtend.heimanClusterRadarCellMountedTableExtend
fn radar_cell_mounted_table() {
    radar_table("cell_mounted_table", "cellMountedTable", 5,
        "Ceiling installation area coordinate table. Format: 'X1,X2,Y1,Y2,height'. Value range: -2000≤X1≤0, 0≤X2≤2000 -2500≤Y1≤0, 0≤Y2≤2500 2300≤height≤3000 Unit:mm",
        "-2000,2000,-2500,2500,2300",
        |c| !(c[0] < -2000 || c[0] > 0 || c[1] < 0 || c[1] > 2000 || c[2] < -2500 || c[2] > 0
            || c[3] < 0 || c[3] > 2500 || c[4] < 2300 || c[4] > 3000),
        "Values out of range for Cell Mounted Table.")
}

// heimanExtend.heimanClusterRadarWallMountedTableExtend
fn radar_wall_mounted_table() {
    radar_table("wall_mounted_table", "wallMountedTable", 4,
        "Wall-mounted installation area coordinate table. Format: 'X1,X2,Y2,height' Value range: -2000≤X1≤0, 0≤X2≤2000 200≤Y2≤4000 1500≤height≤1600  Unit:mm.",
        "-2000,2000,4000,1600",
        |c| !(c[0] < -2000 || c[0] > 0 || c[1] < 0 || c[1] > 2000 || c[2] < 200 || c[2] > 4000
            || c[3] < 1500 || c[3] > 1600),
        "Values out of range for Wall Mounted Table.")
}

// heimanExtend.heimanClusterRadarSubRegionIsolationTableExtend
fn radar_sub_region_isolation_table() {
    radar_table("sub_region_isolation_table", "subRegionIsolationTable", 6,
        "Undetectable area coordinate table. Format: 'x1,x2,y1,y2,z1,z2'. Ranges: X1≤x1≤x2≤X2 When wall-mounted:  200≤y1≤y2≤Y2 0≤z1≤z2≤2300 Ceiling installation: Y1≤y1≤y2≤Y2 0≤z1≤z2≤height Unit:mm",
        "-2000,2000,-2500,2500,2300,3000",
        |c| !(c[0] < -2000 || c[0] > 2000 || c[1] < -2000 || c[1] > 2000),
        "Values out of range for Sub-Region Isolation Table.")
}

// heimanExtend.heimanClusterRadarSenseExtend: occupancy, sensor and fall status from the bitmap
fn radar_sense() {
    extend(#{
        exposes: [
            e::binary("occupancy", access::STATE, true, false).with_description("Indicates if someone is present"),
            e::enum_("sensor_status", access::STATE, ["none", "activity", "unknown"]).with_description("Sensor activity status"),
            e::enum_("fall_status", access::STATE, ["normal", "fall_warning", "fall_alarm", "unknown"]).with_description("Fall detection status"),
        ],
        from_zigbee: [#{ cluster: "msOccupancySensing", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let result = #{};
                if "occupancy" in msg.data {
                    let o = msg.data.occupancy;
                    let sensor = (o >> 1) & 0x07;
                    let fall = (o >> 4) & 0x03;
                    result.occupancy = (o & 0x01) == 1;
                    result.sensor_status = if sensor < 2 { ["none", "activity"][sensor] } else { "unknown" };
                    result.fall_status = if fall < 3 { ["normal", "fall_warning", "fall_alarm"][fall] } else { "unknown" };
                }
                result
            } }],
    })
}

// heimanExtend.heimanClusterLegacyIlluminanceExtend: measuredValue as `ambient_light`
fn legacy_illuminance() {
    extend(#{
        exposes: [e::numeric("ambient_light", access::STATE_GET).with_unit("Lx").with_description("ambient illuminance in lux")],
        from_zigbee: [#{ cluster: "msIlluminanceMeasurement", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.measuredValue;
                if v == () { () } else { #{ ambient_light: v } }
            } }],
        to_zigbee: [#{ key: ["ambient_light"], convert_get: |key, meta| [zcl::read("msIlluminanceMeasurement", ["measuredValue"])] }],
    })
}

// heimanExtend.sensitivity(args)
fn sensitivity(args) {
    let options = #{ name: "sensitivity", lookup: [["high", 0], ["medium", 1], ["low", 2]],
        cluster: "heimanClusterRadar", attribute: "sensitivity",
        description: "sensitivity for PIR sensor", access: "ALL" };
    options += args;
    enum_lookup(options)
}

// heimanExtend.radarDelayTime()
fn radar_delay_time() {
    numeric(#{ name: "radar_delay_time", cluster: "msOccupancySensing", attribute: "ultrasonicOToUDelay",
        description: "Occupied to unoccupied delay", value_min: 60, value_max: 3600, access: "ALL" })
}

// The radar sensors' configure: binds, then reads of illuminance, delay and radar settings
fn radar_configure() {
    let ep1 = #{ endpoint: 1 };
    [
        zcl::bind("msOccupancySensing", ep1), zcl::bind("msIlluminanceMeasurement", ep1),
        zcl::bind("heimanClusterRadar", ep1), zcl::bind("haDiagnostic", ep1),
        zcl::read("msIlluminanceMeasurement", ["measuredValue"], ep1),
        zcl::read("msOccupancySensing", ["ultrasonicOToUDelay"], ep1),
        zcl::read("heimanClusterRadar", ["enableIndicator", "sensitivity"], #{ endpoint: 1, manufacturer_code: 0x120b }),
    ]
}

// heimanExtend.heimanClusterDeviceFaultState: m.text on attribute 0x0002, its converter replaced
fn device_fault_state() {
    let names = ["normal", "smoke_fault", "co_fault", "gas_fault", "co2_fault", "temperature_fault",
        "humidity_fault", "air_quality_fault", "vibrator_fault", "illuminance_fault", "pir_fault",
        "radar_fault", "dust_pollution_fault"];
    [
        without_from_zigbee(text(#{ name: "fault_state", cluster: "heimanClusterSpecial",
            attribute: #{ id: 0x0002, type: "uint16" }, description: "device fault state", access: "STATE_GET" })),
        extend(#{ from_zigbee: [#{ cluster: "heimanClusterSpecial", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                if msg.data.sensorFaultState == () { return (); }
                let v = js_number(msg.data.sensorFaultState);
                let text = if v >= 0 && v < names.len() && v == v.floor() { names[v.to_int()] } else { "unknown" };
                #{ fault_state: text }
            } }] }),
    ]
}

// heimanExtend.heimanClusterSensorWifiExposure: Wi-Fi and server settings as char strings
fn sensor_wifi_exposure() {
    let keys = [
        ["wifi_ssid", "wifiSsid", 0x2000, "Current WiFi SSID"],
        ["wifi_password", "wifiPassword", 0x2001, "Current WiFi Password"],
        ["wifi_ssid_candidate", "wifiSsidCandidate", 0x2002, "Candidate WiFi SSID"],
        ["wifi_password_candidate", "wifiPasswordCandidate", 0x2003, "Candidate WiFi Password"],
        ["server_url", "serverUrl", 0x2006, "Current Server URL"],
        ["server_url_candidate", "serverUrlCandidate", 0x2007, "Candidate WiFi Server URL"],
    ];
    let of = |key| { for k in keys { if k[0] == key { return k; } } () };
    extend(#{
        exposes: keys.map(|k| e::text(k[0], access::ALL).with_description(k[3])),
        from_zigbee: [#{ cluster: "heimanClusterSpecial", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let result = #{};
                for k in keys {
                    if msg.data[k[1]] != () { result[k[0]] = msg.data[k[1]]; }
                }
                result
            } }],
        to_zigbee: [#{ key: keys.map(|k| k[0]),
            convert_set: |key, value, meta| {
                let state = #{};
                state[key] = value;
                #{ actions: [zcl::write("heimanClusterSpecial", of.call(key)[2], "char_str", value)], state: state }
            },
            convert_get: |key, meta| [zcl::read("heimanClusterSpecial", [of.call(key)[2]])] }],
    })
}

// A camera trigger of heimanClusterSpecial: command `id` (manufacturer 0x120b) on `/set`
fn camera_trigger(name, value, id, description) {
    extend(#{
        exposes: [e::enum_(name, access::SET, [value]).with_description(description)],
        to_zigbee: [#{ key: [name], convert_set: |key, value, meta| {
            let state = #{};
            state[key] = value;
            #{ actions: [zcl::command("heimanClusterSpecial", id, [], #{ manufacturer_code: 0x120b })], state: state }
        } }],
    })
}

// heimanExtend.heimanClusterSensorActiveTrigger
fn sensor_active_trigger() {
    camera_trigger("camera_active_trigger", "active", 0x01, "Trigger the camera to take a picture.")
}

// heimanExtend.heimanClusterSensorTestTrigger
fn sensor_test_trigger() {
    camera_trigger("camera_test_trigger", "test", 0x02, "Trigger camera and wifi/server connection test.")
}

// fzLocal.heiman_scenes
fn fz_heiman_scenes() {
    #{ cluster: "heimanSpecificScenes", types: ["commandAtHome", "commandGoOut", "commandCinema", "commandRepast", "commandSleep"],
       convert: |msg, meta| {
           let action = switch msg.type {
               "commandCinema" => "cinema", "commandAtHome" => "at_home", "commandSleep" => "sleep",
               "commandGoOut" => "go_out", "commandRepast" => "repast",
           };
           if action != () { #{ action: action } }
       } }
}

// lib/heiman.ts addCustomClusterHeimanSpecificScenes
fn specific_scenes_cluster() {
    custom_cluster("heimanSpecificScenes", 0xfc80, #{}, #{ manufacturer_code: 0x120b, commands: #{
        cinema: #{ id: 0xf0, parameters: [] }, atHome: #{ id: 0xf1, parameters: [] },
        sleep: #{ id: 0xf2, parameters: [] }, goOut: #{ id: 0xf3, parameters: [] },
        repast: #{ id: 0xf4, parameters: [] },
    } })
}
