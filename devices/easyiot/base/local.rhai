// Converters local to herdsman's src/devices/easyiot.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_easyiot_action()`.

// fzLocal.easyiot_action: toggle is `single`, on `double`, off `long`, after the button (the
// endpoint): `1_single`
fn fz_easyiot_action() {
    #{ cluster: "genOnOff", types: ["commandOn", "commandOff", "commandToggle"],
       convert: |msg, meta| {
           let press = switch msg.type { "commandToggle" => "single", "commandOn" => "double", "commandOff" => "long" };
           let buttons = switch meta.model { "ZB-WB01" => 1, "ZB-WB02" => 2, "ZB-WB03" => 3, "ZB-WB08" => 8, _ => 0 };
           let button = if buttons == 0 { "" }
               else if msg.endpoint >= 1 && msg.endpoint <= buttons { `${msg.endpoint}_` }
               else { "undefined_" };
           #{ action: `${button}${press}` }
       } }
}

// ZB-IR01's air conditioner brands: [name, first kfid, last kfid] (protocolUtils.acBrandModels)
const AC_BRANDS = [
    ["gree", 0, 19], ["haier", 20, 39], ["midea", 40, 59], ["changhong", 60, 79], ["chigo", 80, 99],
    ["aux", 100, 119], ["tcl", 120, 139], ["hisense", 140, 159], ["kelon", 160, 179],
    ["xiaomi", 180, 189], ["hitachi", 190, 209], ["natpanasonic", 210, 235], ["toshiba", 236, 245],
    ["galanz", 246, 259], ["mitsubishiheavy", 260, 279], ["mitsubishielectric", 280, 299],
    ["samsung", 300, 319], ["lg", 320, 329], ["whirlpool", 330, 339], ["electrolux", 340, 349],
    ["konka", 350, 359], ["daikin", 360, 389], ["sharp", 390, 409], ["trane", 410, 419],
    ["skyworth", 420, 429], ["york", 430, 443], ["fujitsu", 444, 459], ["shinco", 460, 469],
    ["yangzi", 470, 479], ["mbo", 480, 489], ["mcquay", 490, 499], ["frestech", 500, 506],
    ["xiaoya", 507, 509], ["tica", 510, 515], ["sast", 516, 519], ["littleswan", 520, 529],
    ["sanyo", 530, 559], ["royalsta", 560, 565], ["rca", 566, 569], ["lejn", 570, 573],
    ["rowa", 574, 589], ["casarte", 590, 595], ["carrier", 596, 619], ["giwee", 620, 622],
    ["jensany", 623, 629], ["hualing", 630, 639], ["gome", 640, 644], ["gelin", 645, 655],
    ["chunlan", 656, 666], ["aoli", 667, 669], ["aucma", 670, 675], ["shuanglu", 676, 679],
    ["jiwu", 680, 683], ["leader", 684, 688], ["tomsen", 689, 693], ["hyundai", 694, 699],
    ["panda", 700, 704], ["xyingyan", 705, 709], ["shenhua", 710, 712], ["pascmio", 713, 714],
    ["yuetu", 715, 719], ["fzm", 720, 721], ["xft", 722, 723], ["boyin", 724, 725],
    ["huabao", 726, 729], ["daewoo", 730, 735], ["conrowa", 736, 739], ["guqiao", 740, 745],
    ["huake", 746, 749], ["huamei", 750, 754], ["jinsong", 755, 759], ["risuo", 760, 764],
    ["shenbao", 765, 769], ["wanbao", 770, 774], ["neitian", 775, 779], ["electra", 780, 784],
    ["bluestar", 785, 789], ["voltas", 790, 794], ["akira", 795, 799], ["panlisen", 800, 801],
    ["rasonic", 802, 809], ["palcsicons", 810, 811], ["itan", 812, 814], ["whircipol", 815, 819],
    ["changgu", 820, 824], ["funiki", 825, 829], ["yiruite", 830, 834], ["sanzuan", 835, 839],
    ["deroxi", 840, 844], ["fedders", 845, 849], ["paonoca", 850, 854], ["wuq", 855, 859],
    ["sinro", 860, 864], ["insignia", 865, 869], ["elco", 870, 874], ["vicoo", 875, 879],
    ["gmcc", 880, 884], ["xinshiji", 885, 889], ["bendao", 890, 894], ["sumsaxng", 895, 899],
    ["jinxing", 900, 904], ["mitsein", 905, 909], ["ek", 910, 914], ["kingair", 915, 919],
    ["aqua", 920, 924], ["unionaire", 925, 929], ["korechi", 930, 939], ["inventor", 940, 944],
    ["xingfeidq", 945, 949], ["xffh", 950, 954], ["dizhi", 955, 959], ["winia", 960, 964],
    ["pascmio1", 965, 969], ["chuangye", 970, 974], ["shacopu", 975, 979], ["panwosoci", 980, 984],
    ["shineleaf", 985, 989], ["panatomic", 990, 994], ["paonoca1", 995, 999],
    ["geling", 1000, 1004], ["sharbo", 1005, 1009], ["hangtiandianqi", 1010, 1014],
    ["dongbao", 1015, 1019], ["toyo", 1020, 1024], ["shangling", 1025, 1029], ["teco", 1030, 1034],
    ["airwell", 1035, 1039], ["combine", 1040, 1042], ["feige", 1043, 1045],
    ["partsoinc", 1046, 1049], ["nikai", 1050, 1052], ["mitsubishiheavy_haier", 1053, 1055],
    ["voton", 1056, 1059], ["tadiran", 1060, 1061], ["lexin", 1062, 1063], ["nuolin", 1064, 1066],
    ["xiamenyilin", 1067, 1069], ["horshron", 1070, 1071], ["levante", 1072, 1073],
    ["guanyuan", 1074, 1075], ["lilytech", 1076, 1078], ["sunny", 1079, 1080],
    ["viomi", 1081, 1082], ["soyea", 1082, 1085], ["serene", 1086, 1088], ["cheblo", 1089, 1094],
    ["smartmi", 1095, 1099], ["bosch", 1100, 1104], ["partmusic", 1105, 1109],
    ["funiki1", 1110, 1114], ["hilaire", 1115, 1116], ["hkc", 1117, 1119],
    ["bluestar1", 1120, 1125], ["teco1", 1126, 1128], ["paohanic", 1129, 1131],
    ["nintaus", 1132, 1136], ["olimpiasplendid", 1137, 1139], ["philips", 1140, 1145],
    ["fortress", 1146, 1147], ["meilihongzuan", 1148, 1149], ["tica1", 1150, 1154],
    ["junda", 1155, 1159], ["electra1", 1160, 1162], ["mingyi", 1163, 1165], ["ifb", 1166, 1167],
    ["kingsfin", 1168, 1169], ["onida", 1170, 1172], ["suittc", 1173, 1175], ["colmo", 1176, 1177],
    ["duozuanhua", 1178, 1179], ["huikang", 1180, 1181], ["gibson", 1182, 1189],
    ["first", 1190, 1191], ["jhs", 1192, 1193], ["meiling", 1194, 1197], ["maxe", 1198, 1201],
    ["skg", 1202, 1203], ["acl", 1204, 1205], ["tongyi", 1206, 1207], ["tianyuan", 1208, 1209],
    ["tianhui", 1210, 1211], ["tianjin", 1212, 1213], ["tair", 1214, 1215], ["macro", 1216, 1219],
    ["xinle", 1220, 1223], ["xinhuabao", 1224, 1225], ["xiongdi", 1226, 1227],
    ["benwin", 1228, 1229], ["sanshui", 1230, 1231], ["phlgco", 1232, 1233],
    ["linkcool", 1234, 1235], ["nec", 1236, 1238], ["lanbo", 1239, 1249], ["changling", 1250, 1259],
    ["jinli", 1260, 1261], ["huifeng", 1262, 1265], ["huanghe", 1266, 1267], ["hailin", 1268, 1269],
    ["cih", 1270, 1271], ["meico", 1272, 1273], ["museen", 1274, 1275], ["millink", 1276, 1277],
    ["mistral", 1278, 1279], ["mljd", 1280, 1281], ["bole", 1282, 1285], ["sacon", 1286, 1290],
    ["weili", 1291, 1295], ["sova", 1296, 1297], ["zymbo", 1298, 1299], ["weiteli", 1300, 1301],
    ["kenwood", 1302, 1304], ["gee", 1305, 1306], ["hneyrea", 1307, 1308], ["langge", 1309, 1313],
    ["oudian", 1314, 1315], ["pgtess", 1316, 1317], ["panwosoci1", 1318, 1319],
    ["partsonic", 1320, 1321], ["twinswan", 1322, 1323], ["shengsong", 1324, 1325],
    ["pamosautc", 1326, 1327], ["caixing", 1328, 1329], ["cmv", 1330, 1331],
    ["dongxia", 1332, 1333], ["guangda", 1334, 1335], ["geyang", 1336, 1337], ["gchv", 1338, 1339],
    ["huayi", 1340, 1342], ["sunburg", 1343, 1344], ["boerka", 1345, 1346], ["aite", 1347, 1348],
    ["aidelong", 1349, 1350], ["dajinxing", 1351, 1352], ["dometic", 1353, 1354],
    ["museen1", 1274, 1275],
];

// seTunneling `transferData` on `tunnel`, not waited for
fn tunnel(tunnel_id, data) {
    zcl::command("seTunneling", "transferData", #{ tunnelId: tunnel_id, data: data }, #{ disable_default_response: true })
}

// protocolUtils.buildCommand: [command, byte2, byte3, byte4, 0, xor of the five]
fn ir_command(command, byte2, byte3, byte4) {
    let data = buffer::from([command, byte2, byte3, byte4, 0]);
    let xor = 0;
    for b in data { xor = xor ^ b; }
    data.push(xor);
    data
}

// `list.join(", ")`
fn join(list) {
    let s = "";
    for (x, i) in list { if i > 0 { s += ", "; } s += x; }
    s
}

// `Number.isInteger(v)`
fn is_integer(v) {
    let t = type_of(v);
    t == "i64" || (t == "f64" && v.is_finite() && v == v.floor())
}

fn is_number(v) { let t = type_of(v); t == "i64" || t == "f64" }

// the received bytes in hex: `last_received_command` (IR, RS485 / RS232)
fn fz_tunnel_hex(key) {
    #{ cluster: "seTunneling", types: ["commandTransferData"],
       convert: |msg, meta| { let r = #{}; r[key] = msg.data.data.to_hex(); r } }
}

// ZB-SP1000: the status byte of a `0x80 0x00` frame
fn fz_sp1000_status() {
    #{ cluster: "seTunneling", types: ["commandTransferData"],
       convert: |msg, meta| {
           let d = msg.data.data;
           if d.byte(0) == 0x80 && d.len() > 1 && d[1] == 0 {
               #{ last_received_status: if d.len() > 4 { d[4] } else { () } }
           }
       } }
}

// ZB-24GMS02: the calibration progress of a `0x0603` frame
fn fz_radar_calibration() {
    #{ cluster: "seTunneling", types: ["commandTransferData"],
       convert: |msg, meta| {
           let d = msg.data.data;
           if d == () || d.len() < 5 { return (); }
           if d[0] == 0x03 && d[1] == 0x06 && d[4] >= 0 && d[4] <= 100 { #{ auto_calibration_progress: d[4] } }
       } }
}

// occupancy as a number (bit 0 only when it is 1) or a truth value
fn fz_occupancy() {
    #{ cluster: "occupancySensing", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           if !msg.data.contains("occupancy") { return (); }
           let raw = msg.data.occupancy;
           let r = #{};
           r[postfix_with_endpoint_name("occupancy", msg, meta)] = if is_number(raw) { raw == 1 } else { js_truthy(raw) };
           r
       } }
}

fn tz_send_command() {
    #{ key: ["send_command"],
       convert_set: |key, value, meta| {
           if !js_truthy(value) { throw "There is no IR code to send"; }
           [tunnel(0, buffer::from_hex(value))]
       } }
}

// an air conditioner button (deviceType 1) of ZB-IR01
fn ac_button(key, button, value, state) {
    let s = #{};
    s[key] = state;
    #{ actions: [tunnel(0, ir_command(0x86, 0x01, button, value))], state: s }
}

fn tz_ac_power() {
    #{ key: ["ac_power"],
       convert_set: |key, value, meta| {
           if value != "on" && value != "off" { throw "ac_power must be 'on' or 'off'"; }
           ac_button(key, 0x00, if value == "on" { 0 } else { 1 }, value)
       } }
}

fn tz_ac_temperature() {
    #{ key: ["ac_temperature"],
       convert_set: |key, value, meta| {
           if !is_integer(value) || value < 16 || value > 32 { throw "ac_temperature must be 16-32"; }
           ac_button(key, 0x02, (value - 16).to_int(), value)
       } }
}

// a button with named values: [[name, value], ..] in herdsman's order
fn ac_choice(key, button, names) {
    #{ key: [key],
       convert_set: |key, value, meta| {
           for n in names {
               if n[0] == value { return ac_button(key, button, n[1], value); }
           }
           throw `${key} must be one of: ${join(names.map(|n| n[0]))}`;
       } }
}

fn tz_ac_mode() {
    ac_choice("ac_mode", 0x01, [["auto", 0], ["cooling", 1], ["dehumidification", 2], ["air_supply", 3], ["heating", 4]])
}

fn tz_ac_wind_speed() {
    ac_choice("ac_wind_speed", 0x04, [["auto", 0], ["low", 1], ["medium", 2], ["high", 3], ["strong", 4]])
}

// the remote of a brand: its kfid (the brand's range) with command 0x80
fn tz_ac_kfid_offset() {
    #{ key: ["ac_kfid_offset_model"],
       convert_set: |key, value, meta| {
           let kfid = value.ac_kfid_offset;
           let letters = "";
           for c in js_string(value.ac_brand).to_chars() {
               if (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') { letters += c; } else { break; }
           }
           if letters == "" { throw "Cannot read properties of null (reading '0')"; }
           let brand = letters.to_lower();
           let range = ();
           for b in global::AC_BRANDS { if b[0] == brand { range = b; break; } }
           if range == () {
               throw `ac_brand must be one of: ${join(global::AC_BRANDS.map(|b| b[0]))}`;
           }
           // JavaScript: comparisons with undefined are false, `undefined & 0xff` is 0
           if kfid != () && (kfid < range[1] || kfid > range[2]) {
               throw `ac_kfid_offset ${js_string(kfid)} is out of range for brand ${brand} (valid range: ${range[1]}-${range[2]})`;
           }
           let k = if kfid == () { 0 } else { js_number(kfid).to_int() };
           #{ actions: [tunnel(0, ir_command(0x80, 0x01, (k >> 8) & 0xff, k & 0xff))], state: #{ kfid_offset: value } }
       } }
}

// ZB-SP1000: play a voice (`[1, 0, 2, 0x21, id (uint16 LE)]`) or set the volume, on tunnel 1
fn tz_sp1000_play_voice() {
    #{ key: ["play_voice"],
       convert_set: |key, value, meta| {
           if !js_truthy(value) { throw "There is no text to send"; }
           let id = js_number(value).to_int();
           [tunnel(1, buffer::from([0x01, 0x00, 0x02, 0x21, id & 0xff, (id >> 8) & 0xff]))]
       } }
}

fn tz_sp1000_set_volume() {
    #{ key: ["set_volume"],
       convert_set: |key, value, meta| {
           if !js_truthy(value) { throw "There is no text to send"; }
           [tunnel(1, buffer::from([0x02, 0x00, 0x01, 0x20, js_number(value).to_int() & 0xff]))]
       } }
}

// RS485 / RS232 settings as data points: baud rate 0x0201 (uint32 LE), parity 0x0205 and stop
// bits 0x0209 (enum8), on tunnel 1; the state is `rs485_config` for both keys
fn tz_serial_config() {
    #{ key: ["rs485_config", "rs232_config"],
       convert_set: |key, value, meta| {
           assert_object(value, "rs485_config must be an object");
           let data = [];
           if value.baud_rate != () {
               let rates = ["1200", "2400", "4800", "9600", "19200", "38400", "57600", "115200", "230400", "460800", "921600"];
               let rate = js_string(value.baud_rate);
               if !rates.contains(rate) { throw `baud_rate must be one of: ${join(rates)}`; }
               let buf = buffer::from([0x01, 0x02, 0x04, 0x23, 0, 0, 0, 0]);
               buf.write_uint32_le(parse_int(rate), 4);
               data += buf;
           }
           if value.parity != () {
               let parity = switch js_string(value.parity) { "none" => 0, "even" => 1, "odd" => 2 };
               if parity == () { throw "parity must be one of: none, even, odd"; }
               data += [0x05, 0x02, 0x01, 0x30, parity];
           }
           if value.stop_bits != () {
               let bits = switch js_string(value.stop_bits) { "1" => 0, "1.5" => 1, "2" => 2 };
               // JavaScript lists the integer keys first
               if bits == () { throw "stop_bits must be one of: 1, 2, 1.5"; }
               data += [0x09, 0x02, 0x01, 0x30, bits];
           }
           if data.is_empty() { throw "At least one of baud_rate, parity, or stop_bits must be specified"; }
           #{ actions: [tunnel(1, data)], state: #{ rs485_config: value } }
       } }
}

// ZB-24GMS02: the detection range in decimetres (`[7, 6, 1, 0x20, dm]` on tunnel 1)
fn tz_detection_range() {
    #{ key: ["detection_range"],
       convert_set: |key, value, meta| {
           let range = js_number(value);
           if !range.is_finite() { throw "detection_range must be a number"; }
           if range < 0.7 || range > 10.0 { throw "detection_range must be between 0.7 and 10 meters"; }
           let dm = math_round(range * 10.0).to_int();
           #{ actions: [tunnel(1, buffer::from([0x07, 0x06, 0x01, 0x20, dm & 0xff]))], state: #{ detection_range: range } }
       } }
}

fn tz_work_mode() {
    #{ key: ["work_mode"],
       convert_set: |key, value, meta| {
           let modes = [["pirOnly", 1], ["radarOnly", 2], ["pirRadarAnd", 3], ["occupied_first", 4], ["unoccupied_first", 5]];
           for m in modes {
               if m[0] == value {
                   return #{ actions: [zcl::write("occupancySensing", 65025, "enum8", m[1], #{ disable_default_response: true })],
                             state: #{ work_mode: value } };
               }
           }
           throw "work_mode must be one of: pirOnly, radarOnly, pirRadarAnd, occupied_first, unoccupied_first";
       },
       convert_get: |key, meta| [zcl::read("occupancySensing", ["65025"])] }
}

// a delay in seconds, attribute `id` (uint16)
fn tz_delay(key, id) {
    #{ key: [key],
       convert_set: |key, value, meta| {
           let delay = js_number(value);
           if !is_integer(delay) || delay < 0 || delay > 65535 { throw `${key} must be an integer between 0 and 65535`; }
           let s = #{};
           s[key] = delay;
           #{ actions: [zcl::write("occupancySensing", id, "uint16", delay, #{ disable_default_response: true })], state: s }
       },
       convert_get: |key, meta| [zcl::read("occupancySensing", [js_string(id)])] }
}

// the coefficients (uint16 LE, 30 when not a number) after `[1, 6, 6, 0x4c]`, on tunnel 1
fn tz_auto_calibration() {
    #{ key: ["auto_calibration"],
       convert_set: |key, value, meta| {
           assert_object(value, "auto_calibration requires an object");
           let coef = |v| if is_number(v) { v } else { 30 };
           let motion = coef.call(value.motion_coef);
           let hold = coef.call(value.hold_coef);
           let micro = coef.call(value.micro_coef);
           for c in [motion, hold, micro] { if c < 0 || c > 65535 { throw "coef values must be 0-65535"; } }
           let data = buffer::from([0x01, 0x06, 0x06, 0x4c, 0, 0, 0, 0, 0, 0]);
           data.write_uint16_le(motion.to_int() & 0xffff, 4);
           data.write_uint16_le(hold.to_int() & 0xffff, 6);
           data.write_uint16_le(micro.to_int() & 0xffff, 8);
           #{ actions: [tunnel(1, data)],
              state: #{ auto_calibration_started: true, auto_calibration: #{ motion_coef: motion, hold_coef: hold, micro_coef: micro } } }
       } }
}

// ZB-ZL01: a PIN code as `[length, utf-8 bytes]`
fn pin_bytes(pin) {
    let bytes = buffer::from_utf8(pin);
    buffer::from([pin.len()]) + bytes
}

fn lock_command(command, payload) {
    zcl::command("closuresDoorLock", command, payload, #{ disable_default_response: true })
}

fn tz_zl01_unlock() {
    #{ key: ["unlock_door"],
       convert_set: |key, value, meta| {
           assert_string(value, "PIN code must be a string");
           [lock_command("unlockDoor", #{ pincodevalue: pin_bytes(value) })]
       } }
}

fn tz_zl01_unlock_with_timeout() {
    #{ key: ["unlock_door_with_timeout"],
       convert_set: |key, value, meta| {
           assert_object(value, "PIN code must be an object");
           if value.pin_code == () { throw "Cannot read properties of undefined (reading 'length')"; }
           [lock_command("unlockDoorWithTimeout", #{ timeout: value.timeout, pincodevalue: pin_bytes(value.pin_code) })]
       } }
}

// a temporary PIN: the times in seconds since 2000 (UTC)
fn tz_zl01_ephemeral_pin() {
    #{ key: ["ephemeral_pin_code"],
       convert_set: |key, value, meta| {
           assert_object(value, "ephemeral_pin_code requires an object with start_time, end_time, userid, valid_times, and pincode");
           if !is_number(value.start_time) { throw "start_time must be a number (UNIX timestamp in seconds)"; }
           if !is_number(value.end_time) { throw "end_time must be a number (UNIX timestamp in seconds)"; }
           if !is_number(value.userid) { throw "userid must be a number (0-65535)"; }
           if !is_number(value.valid_times) { throw "valid_times must be a number (0-255)"; }
           if type_of(value.pincode) != "string" { throw "pincode must be a string"; }
           [lock_command("setEphemeralPin", #{
               startTime: value.start_time - 946684800, endTime: value.end_time - 946684800,
               userid: value.userid, validTimes: value.valid_times, pincodevalue: buffer::from_utf8(value.pincode) })]
       } }
}

fn tz_zl01_clear_ephemeral_pin() {
    #{ key: ["ephemeral_clear_pin_code"],
       convert_set: |key, value, meta| {
           assert_object(value, "ephemeral_clear_pin_code requires an object with userid");
           if !is_number(value.userid) { throw "userid must be a number (0-65535)"; }
           [lock_command("clearEphemeralPin", #{ userid: value.userid })]
       } }
}

fn tz_zl01_clear_all_ephemeral_pins() {
    #{ key: ["ephemeral_clear_all_pin_code"],
       convert_set: |key, value, meta| [lock_command("clearAllEphemeralPins", #{})] }
}
