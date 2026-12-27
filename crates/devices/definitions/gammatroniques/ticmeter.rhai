// GammaTroniques TICMeter — TICMeter pour Linky
// Port of the zigbee-herdsman-converters definition (src/devices/gmmts.ts, "TICMeter").
//
// What is exposed, polled and reported follows the meter's TIC mode, contract, electrical mode
// and producer mode, which herdsman keeps in its globalStore (here the device's store): the
// exposes function fills it from the options, else from what the meter sent, as herdsman's
// does, and the poll and configure read it. zigbee2mqtt computes the exposes only when it
// publishes them; here a responder signals a change when the meter sends another TIC mode,
// electrical mode or contract, or its first injected power. Dates are formatted whatever the
// width of the integer the meter sends them as (herdsman's converter fails on a 64-bit one,
// a BigInt). The `translation` option doesn't rewrite the options' descriptions, which
// herdsman's exposes function does as a side effect (with the descriptions shifted by one).

const MODE_TIC = ["HISTORIQUE", "STANDARD", "AUTO"];
const MODE_ELEC = ["MONOPHASE", "TRIPHASE", "AUTO"];
const TRANSLATION_FR = "FRANCAIS";

// herdsman's `ticmeterDatas`, in its order: the attribute (`clust`, `attr`), its type, unit,
// whether it is polled, the TIC mode, contract, electrical mode and producer mode it belongs
// to, its English and French names and descriptions (`ticmeterDatasFRTranslation`)
const DATAS = [
    #{ attr: "ticMode", key: "tic_mode", clust: "manuSpecificGmmts", type: "enum", unit: "", poll: true, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "TIC_Mode", desc: "TIC_Communication_Mode", name_fr: "Mode_TIC", desc_fr: "Mode_de_communication_TIC", values: ["HISTORIQUE", "STANDARD", "AUTO"] },
    #{ attr: "elecMode", key: "elec_mode", clust: "manuSpecificGmmts", type: "enum", unit: "", poll: true, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Electric_Mode", desc: "Meter_Electric_Mode", name_fr: "Mode_electrique", desc_fr: "Mode_de_electrique_du_compteur", values: ["MONOPHASE", "TRIPHASE", "AUTO"] },
    #{ attr: "contractType", key: "contract_type", clust: "manuSpecificGmmts", type: "string", unit: "", poll: true, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Tariff_Option", desc: "Tariff_Option", name_fr: "Option_tarifaire", desc_fr: "Option_tarifaire" },
    #{ attr: "uptime", key: "uptime", clust: "manuSpecificGmmts", type: "numeric", unit: "s", poll: true, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Uptime", desc: "Duration_since_last_restart", name_fr: "Duree_de_fonctionnement", desc_fr: "Duree_depuis_le_dernier_redemarrage" },
    #{ attr: "refreshRate", key: "refresh_rate", clust: "manuSpecificGmmts", type: "read/write numeric", unit: "s", poll: true, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Refresh_Rate", desc: "Time_between_refreshes", name_fr: "Duree_actualisation", desc_fr: "Duree_entre_les_actualisations", min: 30, max: 300 },
    #{ attr: "meterSerialNumber", key: "meter_serial_number", clust: "seMetering", type: "string", unit: "", poll: true, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Identifier", desc: "Meter_serial_number", name_fr: "Identifiant", desc_fr: "Numero_de_serie_du_compteur" },
    #{ attr: "maxContractPower", key: "max_contract_power", clust: "manuSpecificGmmts", type: "numeric", unit: "kVA", poll: true, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Max_Contract_Power", desc: "Max_Contract_Power", name_fr: "Puissance_Max_contrat", desc_fr: "Puissance_Max_contrat" },
    #{ attr: "currentSummDelivered", key: "current_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Total_Index", desc: "Sum_of_all_Index", name_fr: "Index_total", desc_fr: "Somme_de_tous_les_index" },
    #{ attr: "currentTier1SummDelivered", key: "current_tier1_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "BASE", elec: "AUTO", prod: false, name: "BASE_Index", desc: "Base_Tariff_Index", name_fr: "Index_BASE", desc_fr: "Index_Tarif_Base" },
    #{ attr: "currentTier1SummDelivered", key: "current_tier1_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "HCHP", elec: "AUTO", prod: false, name: "Off-Peak_Index", desc: "Off-Peak_Tariff_Index", name_fr: "Index_HC", desc_fr: "Index_Tarif_Heures_Creuses" },
    #{ attr: "currentTier2SummDelivered", key: "current_tier2_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "HCHP", elec: "AUTO", prod: false, name: "Peak_Index", desc: "Peak_Tariff_Index", name_fr: "Index_HP", desc_fr: "Index_Tarif_Heures_Pleines" },
    #{ attr: "currentTier1SummDelivered", key: "current_tier1_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "EJP_Normal_Hours_Index", desc: "EJP_Normal_Hours_Tariff_Index", name_fr: "Index_EJP_HN", desc_fr: "Index_Tarif_EJP_Heures_Normales" },
    #{ attr: "currentTier2SummDelivered", key: "current_tier2_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "EJP_Mobile_Peak_Hours_Index", desc: "EJP_Mobile_Peak_Hours_Tariff_Index", name_fr: "Index_EJP_HPM", desc_fr: "Index_Tarif_EJP_Heures_de_Pointe_Mobile" },
    #{ attr: "startEJP", key: "start_e_j_p", clust: "manuSpecificGmmts", type: "string", unit: "", poll: false, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "EJP_Notice", desc: "EJP_Notice", name_fr: "Preavis_EJP", desc_fr: "Preavis_EJP" },
    #{ attr: "currentTier1SummDelivered", key: "current_tier1_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "TEMPO", elec: "AUTO", prod: false, name: "BBRHCJB_Index", desc: "Blue_Days_Off-Peak_Tariff_Index", name_fr: "Index_BBRHCJB", desc_fr: "Index_Tarif_Heures_Creuses_Jours_Bleus" },
    #{ attr: "currentTier2SummDelivered", key: "current_tier2_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "TEMPO", elec: "AUTO", prod: false, name: "BBRHPJB_Index", desc: "Blue_Days_Peak_Tariff_Index", name_fr: "Index_BBRHPJB", desc_fr: "Index_Tarif_Heures_Pleines_Jours_Bleus" },
    #{ attr: "currentTier3SummDelivered", key: "current_tier3_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "TEMPO", elec: "AUTO", prod: false, name: "BBRHCJW_Index", desc: "White_Days_Off-Peak_Tariff_Index", name_fr: "Index_BBRHCJW", desc_fr: "Index_Tarif_Heures_Creuses_Jours_Blancs" },
    #{ attr: "currentTier4SummDelivered", key: "current_tier4_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "TEMPO", elec: "AUTO", prod: false, name: "BBRHPJW_Index", desc: "White_Days_Peak_Tariff_Index", name_fr: "Index_BBRHPJW", desc_fr: "Index_Tarif_Heures_Pleines_Jours_Blancs" },
    #{ attr: "currentTier5SummDelivered", key: "current_tier5_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "TEMPO", elec: "AUTO", prod: false, name: "BBRHCJR_Index", desc: "Red_Days_Off-Peak_Tariff_Index", name_fr: "Index_BBRHCJR", desc_fr: "Index_Tarif_Heures_Creuses_Jours_Rouges" },
    #{ attr: "currentTier6SummDelivered", key: "current_tier6_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "AUTO", contract: "TEMPO", elec: "AUTO", prod: false, name: "BBRHPJR_Index", desc: "Red_Days_Peak_Tariff_Index", name_fr: "Index_BBRHPJR", desc_fr: "Index_Tarif_Heures_Pleines_Jours_Rouges" },
    #{ attr: "currentTier7SummDelivered", key: "current_tier7_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Index_7", desc: "Index_7", name_fr: "Index_7", desc_fr: "Index_7" },
    #{ attr: "currentTier8SummDelivered", key: "current_tier8_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Index_8", desc: "Index_8", name_fr: "Index_8", desc_fr: "Index_8" },
    #{ attr: "currentTier9SummDelivered", key: "current_tier9_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Index_9", desc: "Index_9", name_fr: "Index_9", desc_fr: "Index_9" },
    #{ attr: "currentTier10SummDelivered", key: "current_tier10_summ_delivered", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Index_10", desc: "Index_10", name_fr: "Index_10", desc_fr: "Index_10" },
    #{ attr: "currentTarif", key: "current_tarif", clust: "manuSpecificGmmts", type: "string", unit: "", poll: false, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Current_Tariff", desc: "Current_Tariff_Option", name_fr: "Tarif_en_cours", desc_fr: "Option_tarifaire_en_cours" },
    #{ attr: "tomorowColor", key: "tomorow_color", clust: "manuSpecificGmmts", type: "string", unit: "", poll: false, tic: "AUTO", contract: "TEMPO", elec: "AUTO", prod: false, name: "Tomorrow_Color", desc: "Tomorrow_Color", name_fr: "Couleur_demain", desc_fr: "Couleur_demain" },
    #{ attr: "rmsCurrent", key: "rms_current", clust: "haElectricalMeasurement", type: "numeric", unit: "A", poll: false, tic: "AUTO", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Instant_Intensity", desc: "Instant_Intensity", name_fr: "Intensite_instantanee", desc_fr: "Intensite_instantanee" },
    #{ attr: "rmsCurrent", key: "rms_current", clust: "haElectricalMeasurement", type: "numeric", unit: "A", poll: false, tic: "AUTO", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Instant_Intensity_Phase_A", desc: "Instant_Intensity_Phase_A", name_fr: "Intensite_instantanee_Ph_A", desc_fr: "Intensite_instantanee_Phase_A" },
    #{ attr: "rmsCurrentPhB", key: "rms_current_ph_b", clust: "haElectricalMeasurement", type: "numeric", unit: "A", poll: false, tic: "AUTO", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Instant_Intensity_Phase_B", desc: "Instant_Intensity_Phase_B", name_fr: "Intensite_instantanee_Ph_B", desc_fr: "Intensite_instantanee_Phase_B" },
    #{ attr: "rmsCurrentPhC", key: "rms_current_ph_c", clust: "haElectricalMeasurement", type: "numeric", unit: "A", poll: false, tic: "AUTO", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Instant_Intensity_Phase_C", desc: "Instant_Intensity_Phase_C", name_fr: "Intensite_instantanee_Ph_C", desc_fr: "Intensite_instantanee_Phase_C" },
    #{ attr: "rmsCurrentMax", key: "rms_current_max", clust: "haElectricalMeasurement", type: "numeric", unit: "A", poll: true, tic: "HISTORIQUE", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Max_Intensity", desc: "Max_Intensity", name_fr: "Intensite_maximale", desc_fr: "Intensite_maximale" },
    #{ attr: "rmsCurrentMax", key: "rms_current_max", clust: "haElectricalMeasurement", type: "numeric", unit: "A", poll: true, tic: "HISTORIQUE", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Max_Intensity_Phase_A", desc: "Max_Intensity_Phase_A", name_fr: "Intensite_maximale_Ph_A", desc_fr: "Intensite_maximale_Phase_A" },
    #{ attr: "rmsCurrentMaxPhB", key: "rms_current_max_ph_b", clust: "haElectricalMeasurement", type: "numeric", unit: "A", poll: true, tic: "HISTORIQUE", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Max_Intensity_Phase_B", desc: "Max_Intensity_Phase_B", name_fr: "Intensite_maximale_Ph_B", desc_fr: "Intensite_maximale_Phase_B" },
    #{ attr: "rmsCurrentMaxPhC", key: "rms_current_max_ph_c", clust: "haElectricalMeasurement", type: "numeric", unit: "A", poll: true, tic: "HISTORIQUE", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Max_Intensity_Phase_C", desc: "Max_Intensity_Phase_C", name_fr: "Intensite_maximale_Ph_C", desc_fr: "Intensite_maximale_Phase_C" },
    #{ attr: "powerOverrun", key: "power_overrun", clust: "manuSpecificGmmts", type: "numeric", unit: "A", poll: false, tic: "AUTO", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Power_Exceedance", desc: "Power_Exceedance", name_fr: "Depassement_de_puissance", desc_fr: "Depassement_de_puissance" },
    #{ attr: "powerOverrunA", key: "power_overrun_a", clust: "manuSpecificGmmts", type: "numeric", unit: "A", poll: false, tic: "AUTO", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Power_Exceedance_Phase_A", desc: "Power_Exceedance_Phase_A", name_fr: "Depassement_Itensite_Ph_A", desc_fr: "Depassement_de_puissance_Phase_A" },
    #{ attr: "powerOverrunB", key: "power_overrun_b", clust: "manuSpecificGmmts", type: "numeric", unit: "A", poll: false, tic: "AUTO", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Power_Exceedance_Phase_B", desc: "Power_Exceedance_Phase_B", name_fr: "Depassement_Itensite_Ph_B", desc_fr: "Depassement_de_puissance_Phase_B" },
    #{ attr: "powerOverrunC", key: "power_overrun_c", clust: "manuSpecificGmmts", type: "numeric", unit: "A", poll: false, tic: "AUTO", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Power_Exceedance_Phase_C", desc: "Power_Exceedance_Phase_C", name_fr: "Depassement_Itensite_Ph_C", desc_fr: "Depassement_de_puissance_Phase_C" },
    #{ attr: "apparentPower", key: "apparent_power", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: false, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Apparent_Power", desc: "Apparent_Power", name_fr: "Puissance_Apparente", desc_fr: "Puissance_Apparente" },
    #{ attr: "apparentPower", key: "apparent_power", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: false, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Apparent_Power_Phase_A", desc: "Apparent_Power_Phase_A", name_fr: "Puissance_Apparente_Ph_A", desc_fr: "Puissance_Apparente_Phase_A" },
    #{ attr: "apparentPowerPhB", key: "apparent_power_ph_b", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: false, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Apparent_Power_Phase_B", desc: "Apparent_Power_Phase_B", name_fr: "Puissance_Apparente_Ph_B", desc_fr: "Puissance_Apparente_Phase_B" },
    #{ attr: "apparentPowerPhC", key: "apparent_power_ph_c", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: false, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Apparent_Power_Phase_C", desc: "Apparent_Power_Phase_C", name_fr: "Puissance_Apparente_Ph_C", desc_fr: "Puissance_Apparente_Phase_C" },
    #{ attr: "currentSummReceived", key: "current_summ_received", clust: "seMetering", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: true, name: "Injected_Energy_Index", desc: "Injected_Energy_Index", name_fr: "Index_energie_injectee", desc_fr: "Index_energie_injectee" },
    #{ attr: "powerInjected", key: "power_injected", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: true, name: "Injected_Power", desc: "Injected_Power", name_fr: "Puissance_injectee", desc_fr: "Puissance_injectee" },
    #{ attr: "powerMaxInjected", key: "power_max_injected", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: true, name: "Today_Max_Injected_Power", desc: "Max_Injected_Power_Today", name_fr: "Puissance_max_injectee_Auj.", desc_fr: "Puissance_max_injectee_Aujourdhui" },
    #{ attr: "powerMaxInjectedTime", key: "power_max_injected_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: true, name: "Today_Time_Max_Injected_Power", desc: "Date_and_Time_of_Today_Max_Injected", name_fr: "Heure_PMAX_injectee_Auj.", desc_fr: "Date_et_Heure_puissance_max_injectee_aujourdhui" },
    #{ attr: "powerMaxInjectedYesterday", key: "power_max_injected_yesterday", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: true, name: "Yesterday_Max_Injected_Power", desc: "Max_Injected_Power_Yesterday", name_fr: "Puissance_max_injectee_Hier", desc_fr: "Puissance_max_injectee_Hier" },
    #{ attr: "powerMaxInjectedYesterdayTime", key: "power_max_injected_yesterday_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: true, name: "Yesterday_Time_Max_Injected_Power", desc: "Date_and_Time_of_Yesterday_Max_Injected", name_fr: "Heure_PMAX_injectee_Hier", desc_fr: "Date_et_Heure_puissance_max_injectee_hier" },
    #{ attr: "potentialPresence", key: "potential_presence", clust: "manuSpecificGmmts", type: "numeric", unit: "", poll: true, tic: "HISTORIQUE", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Potential_Presence", desc: "Potential_Presence", name_fr: "Presence_de_potentiels", desc_fr: "Presence_de_potentiels" },
    #{ attr: "hcHours", key: "hc_hours", clust: "manuSpecificGmmts", type: "string", unit: "", poll: false, tic: "AUTO", contract: "HCHP", elec: "AUTO", prod: false, name: "Off-Peak_Hours_Schedule", desc: "Off-Peak_Hours_Schedule", name_fr: "Horaire_Heures_Creuses", desc_fr: "Horaire_Heures_Creuses" },
    #{ attr: "motdetat", key: "motdetat", clust: "manuSpecificGmmts", type: "string", unit: "", poll: true, tic: "AUTO", contract: "AUTO", elec: "AUTO", prod: false, name: "Status_Register", desc: "Meter_Status_Register", name_fr: "Registre_de_Status", desc_fr: "Registre_de_status_du_compteur" },
    #{ attr: "index1Dist", key: "index1_dist", clust: "manuSpecificGmmts", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Distributor_Index_1", desc: "Distributor_Drawn_Energy_Index_1", name_fr: "Index_1_Distributeur", desc_fr: "Index_1_Energie_soutiree_Distributeur" },
    #{ attr: "index2Dist", key: "index2_dist", clust: "manuSpecificGmmts", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Distributor_Index_2", desc: "Distributor_Drawn_Energy_Index_2", name_fr: "Index_2_Distributeur", desc_fr: "Index_2_Energie_soutiree_Distributeur" },
    #{ attr: "index3Dist", key: "index3_dist", clust: "manuSpecificGmmts", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Distributor_Index_3", desc: "Distributor_Drawn_Energy_Index_3", name_fr: "Index_3_Distributeur", desc_fr: "Index_3_Energie_soutiree_Distributeur" },
    #{ attr: "index4Dist", key: "index4_dist", clust: "manuSpecificGmmts", type: "numeric", unit: "Wh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Distributor_Index_4", desc: "Distributor_Drawn_Energy_Index_4", name_fr: "Index_4_Distributeur", desc_fr: "Index_4_Energie_soutiree_Distributeur" },
    #{ attr: "rmsVoltage", key: "rms_voltage", clust: "haElectricalMeasurement", type: "numeric", unit: "V", poll: false, tic: "STANDARD", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Instantaneous_Voltage", desc: "Instantaneous_Effective_Voltage", name_fr: "Tension_instantanee", desc_fr: "Tension_instantanee_efficace" },
    #{ attr: "rmsVoltage", key: "rms_voltage", clust: "haElectricalMeasurement", type: "numeric", unit: "V", poll: false, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Instantaneous_Voltage_Phase_A", desc: "Instantaneous_Effective_Voltage_Phase_A", name_fr: "Tension_instantanee_Ph_A", desc_fr: "Tension_instantanee_efficace_Phase_A" },
    #{ attr: "rmsVoltagePhB", key: "rms_voltage_ph_b", clust: "haElectricalMeasurement", type: "numeric", unit: "V", poll: false, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Instantaneous_Voltage_Phase_B", desc: "Instantaneous_Effective_Voltage_Phase_B", name_fr: "Tension_instantanee_Ph_B", desc_fr: "Tension_instantanee_efficace_Phase_B" },
    #{ attr: "rmsVoltagePhC", key: "rms_voltage_ph_c", clust: "haElectricalMeasurement", type: "numeric", unit: "V", poll: false, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Instantaneous_Voltage_Phase_C", desc: "Instantaneous_Effective_Voltage_Phase_C", name_fr: "Tension_instantanee_Ph_C", desc_fr: "Tension_instantanee_efficace_Phase_C" },
    #{ attr: "averageRmsVoltageMeasPeriod", key: "average_rms_voltage_meas_period", clust: "haElectricalMeasurement", type: "numeric", unit: "V", poll: true, tic: "STANDARD", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Average_Voltage", desc: "Average_Voltage", name_fr: "Tension_moyenne", desc_fr: "Tension_moyenne" },
    #{ attr: "averageRmsVoltageMeasPeriod", key: "average_rms_voltage_meas_period", clust: "haElectricalMeasurement", type: "numeric", unit: "V", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Average_Voltage_Phase_A", desc: "Average_Voltage_Phase_A", name_fr: "Tension_moyenne_Ph_A", desc_fr: "Tension_moyenne_Phase_A" },
    #{ attr: "averageRmsVoltageMeasurePeriodPhB", key: "average_rms_voltage_measure_period_ph_b", clust: "haElectricalMeasurement", type: "numeric", unit: "V", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Average_Voltage_Phase_B", desc: "Average_Voltage_Phase_B", name_fr: "Tension_moyenne_Ph_B", desc_fr: "Tension_moyenne_Phase_B" },
    #{ attr: "averageRmsVoltageMeasPeriodPhC", key: "average_rms_voltage_meas_period_ph_c", clust: "haElectricalMeasurement", type: "numeric", unit: "V", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Average_Voltage_Phase_C", desc: "Average_Voltage_Phase_C", name_fr: "Tension_moyenne_Ph_C", desc_fr: "Tension_moyenne_Phase_C" },
    #{ attr: "activePowerMax", key: "active_power_max", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Today_Max_Power", desc: "Max_Power_Today", name_fr: "Puissance_max_Auj", desc_fr: "Puissance_max_Aujourdhui" },
    #{ attr: "powerMaxTodayTime", key: "power_max_today_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Time_Today_Max_Power", desc: "Date_and_Time_of_Max_Power_Today", name_fr: "Heure_Puissance_max_Auj", desc_fr: "Date_et_Heure_de_la_puissance_max_aujourdhui" },
    #{ attr: "activePowerMax", key: "active_power_max", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Today_Max_Power_Phase_A", desc: "Max_Power_Today_Phase_A", name_fr: "Puissance_max_Auj_Ph_A", desc_fr: "Puissance_max_Aujourdhui_Phase_A" },
    #{ attr: "powerMaxToday1Time", key: "power_max_today1_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Time_Today_Max_Power_Phase_A", desc: "Date_and_Time_of_Today_Max Power_Phase_A", name_fr: "Heure_Puissance_max_Auj_Ph_A", desc_fr: "Date_et_Heure_de_la_puissance_max_aujourdhui_Ph_A" },
    #{ attr: "activePowerMaxPhB", key: "active_power_max_ph_b", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Today_Max_Power_Phase_B", desc: "Max_Power_Today_Phase_B", name_fr: "Puissance_max_Auj_Ph_B", desc_fr: "Puissance_max_Aujourdhui_Phase_B" },
    #{ attr: "powerMaxToday2Time", key: "power_max_today2_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Time_Today_Max_Power_Phase_B", desc: "Date_and_Time_of_Max_Power_Today_Phase_B", name_fr: "Heure_Puissance_max_Auj_Ph_B", desc_fr: "Date_et_Heure_de_la_puissance_max_aujourdhui_Ph_B" },
    #{ attr: "activePowerMaxPhC", key: "active_power_max_ph_c", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Today_Max_Power_Phase_C", desc: "Max_Power_Today_Phase_C", name_fr: "Puissance_max_Auj_Ph_C", desc_fr: "Puissance_max_Aujourdhui_Phase_C" },
    #{ attr: "powerMaxToday3Time", key: "power_max_today3_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Time_Today_Max_Power_Phase_C", desc: "Date_and_Time_of_Max_Power_Today_Phase_C", name_fr: "Heure_Puissance_max_Auj_Ph_C", desc_fr: "Date_et_Heure_de_la_puissance_max_aujourdhui_Ph_C" },
    #{ attr: "activePowerMax", key: "active_power_max", clust: "haElectricalMeasurement", type: "numeric", unit: "W", poll: true, tic: "HISTORIQUE", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Three-Phase_Max_Power", desc: "Three-Phase_Max_Power", name_fr: "Puissance_maximale_triphasee", desc_fr: "Puissance_maximale_triphasee" },
    #{ attr: "powerMaxYesterday", key: "power_max_yesterday", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Yesterday_Max_Power", desc: "Max_Power_Yesterday", name_fr: "Puissance_max_Hier", desc_fr: "Puissance_max_Hier" },
    #{ attr: "powerMaxYesterdayTime", key: "power_max_yesterday_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "MONOPHASE", prod: false, name: "Time_Yesterday_Max_Power", desc: "Date_and_Time_of_Max_Power_Yesterday", name_fr: "Heure_Puissance_max_Hier", desc_fr: "Date_et_Heure_de_la_puissance_max_hier" },
    #{ attr: "powerMaxYesterday1", key: "power_max_yesterday1", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Max_Yesterday_Power_Phase_A", desc: "Max_Power_Yesterday_Phase_A", name_fr: "Puissance_max_Hier_Ph_A", desc_fr: "Puissance_max_Hier_Phase_A" },
    #{ attr: "powerMaxYesterday1Time", key: "power_max_yesterday1_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Time_Yesterday_Max_Power_Phase_A", desc: "DateTime_of_Max_Power_Yesterday_Phase_A", name_fr: "Heure_Puissance_max_Hier_Ph_A", desc_fr: "Date_et_Heure_de_la_puissance_max_hier_Ph_A" },
    #{ attr: "powerMaxYesterday2", key: "power_max_yesterday2", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Max_Yesterday_Power_Phase_B", desc: "Max_Power_Yesterday_Phase_B", name_fr: "Puissance_max_Hier_Ph_B", desc_fr: "Puissance_max_Hier_Phase_B" },
    #{ attr: "powerMaxYesterday2Time", key: "power_max_yesterday2_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Time_Yesterday_Max_Power_Phase_B", desc: "DateTime_of_Max_Power_Yesterday_Phase_B", name_fr: "Heure_Puissance_max_Hier_Ph_B", desc_fr: "Date_et_Heure_de_la_puissance_max_hier_Ph_B" },
    #{ attr: "powerMaxYesterday3", key: "power_max_yesterday3", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Max_Yesterday_Power_Phase_C", desc: "Max_Power_Yesterday_Phase_C", name_fr: "Puissance_max_Hier_Ph_C", desc_fr: "Puissance_max_Hier_Phase_C" },
    #{ attr: "powerMaxYesterday3Time", key: "power_max_yesterday3_time", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "TRIPHASE", prod: false, name: "Time_Yesterday_Max_Power_Phase_C", desc: "DateTime_of_Max_Power_Yesterday_Phase_C", name_fr: "Heure_Puissance_max_Hier_Ph_C", desc_fr: "Date_et_Heure_de_la_puissance_max_hier_Ph_C" },
    #{ attr: "currentIndex", key: "current_index", clust: "manuSpecificGmmts", type: "numeric", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Current_Index", desc: "Current_Tariff_Index_Number", name_fr: "Index_en_cours", desc_fr: "Numereo_de_lindex_tarifaire_en_cours" },
    #{ attr: "calendarSupplierDay", key: "calendar_supplier_day", clust: "manuSpecificGmmts", type: "numeric", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Current_Days_Number", desc: "Current_Supplier_Days_Number", name_fr: "N_jours_en_cours", desc_fr: "N_jours_en_cours_fournisseur" },
    #{ attr: "nextSupplierCalendarDay", key: "next_supplier_calendar_day", clust: "manuSpecificGmmts", type: "numeric", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Next_Day_Number", desc: "Next_Supplier_Day_Number", name_fr: "N_prochain_jour", desc_fr: "N_prochain_jour_fournisseur" },
    #{ attr: "relays", key: "relays", clust: "manuSpecificGmmts", type: "string", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Relay", desc: "Meter_Virtual_Relay", name_fr: "Relais", desc_fr: "Relais_virtuel_du_compteur" },
    #{ attr: "siteId", key: "site_id", clust: "seMetering", type: "string", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "PMR", desc: "Measurement_Reference_Point_Identifier", name_fr: "PMR", desc_fr: "Identifiant_Point_Reference_Mesure" },
    #{ attr: "shortMsg", key: "short_msg", clust: "manuSpecificGmmts", type: "string", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Short_Message", desc: "Short_Message", name_fr: "Message_court", desc_fr: "Message_court" },
    #{ attr: "ultraShortMsg", key: "ultra_short_msg", clust: "manuSpecificGmmts", type: "string", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Ultra-Short_Message", desc: "Ultra-Short_Message", name_fr: "Message_ultra_court", desc_fr: "Message_ultra_court" },
    #{ attr: "ticVersion", key: "tic_version", clust: "manuSpecificGmmts", type: "string", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "TIC_Version", desc: "TIC_Version", name_fr: "Version_de_la_TIC", desc_fr: "Version_de_la_TIC" },
    #{ attr: "date", key: "date", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Meter_Date_and_Time", desc: "Meter_Date_and_Time", name_fr: "Date_et_heure_Compteur", desc_fr: "Date_et_heure_du_compteur" },
    #{ attr: "calendarDay", key: "calendar_day", clust: "manuSpecificGmmts", type: "string", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Next_Day_Profile", desc: "Next_Day_Profile", name_fr: "Profil_prochain_jour", desc_fr: "Profil_du_prochain_jour" },
    #{ attr: "calendarDayPointe", key: "calendar_day_pointe", clust: "manuSpecificGmmts", type: "string", unit: "", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Next_Day_Peak_Profile", desc: "Next_Day_Peak_Profile", name_fr: "Profil_prochain_jour_pointe", desc_fr: "Profil_du_prochain_jour_pointe" },
    #{ attr: "activePower", key: "active_power", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Current_Drawn_Curve_Point", desc: "Current_Drawn_Active_Load_Curve_Point", name_fr: "Point_n_courbe_soutiree", desc_fr: "Point_n_de_la_courbe_de_charge_active_soutiree" },
    #{ attr: "activePowerPhB", key: "active_power_ph_b", clust: "haElectricalMeasurement", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Previous_Drawn_Curve_Point", desc: "Previous_Drawn_Active_Load_Curve_Point", name_fr: "Point_n-1_courbe_soutiree", desc_fr: "Point_n-1_de_la_courbe_de_charge_active_soutiree" },
    #{ attr: "injectedLoadN", key: "injected_load_n", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: true, name: "Current_Injected_Curve_Point", desc: "Current_Injected_Active_Load_Curve_Point", name_fr: "Point_n_courbe_injectee", desc_fr: "Point_n_de_la_courbe_de_charge_active_injectee" },
    #{ attr: "injectedLoadN_1", key: "injected_load_n_1", clust: "manuSpecificGmmts", type: "numeric", unit: "VA", poll: true, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: true, name: "Previous_Injected_Curve_Point", desc: "Previous_Injected_Active_Load_Curve_Point", name_fr: "Point_n-1_courbe_injectee", desc_fr: "Point_n-1_de_la_courbe_de_charge_active_injectee" },
    #{ attr: "totalReactivePower", key: "total_reactive_power", clust: "haElectricalMeasurement", type: "numeric", unit: "VARh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Total_Reactive_Energy_Q1", desc: "Total_Reactive_Energy_Q1", name_fr: "Energie_reactive_Q1_totale", desc_fr: "Energie_reactive_Q1_totale" },
    #{ attr: "reactivePower", key: "reactive_power", clust: "haElectricalMeasurement", type: "numeric", unit: "VARh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Total_Reactive_Energy_Q2", desc: "Total_Reactive_Energy_Q2", name_fr: "Energie_reactive_Q2_totale", desc_fr: "Energie_reactive_Q2_totale" },
    #{ attr: "reactivePowerPhB", key: "reactive_power_ph_b", clust: "haElectricalMeasurement", type: "numeric", unit: "VARh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Total_Reactive_Energy_Q3", desc: "Total_Reactive_Energy_Q3", name_fr: "Energie_reactive_Q3_totale", desc_fr: "Energie_reactive_Q3_totale" },
    #{ attr: "reactivePowerPhC", key: "reactive_power_ph_c", clust: "haElectricalMeasurement", type: "numeric", unit: "VARh", poll: false, tic: "STANDARD", contract: "AUTO", elec: "AUTO", prod: false, name: "Total_Reactive_Energy_Q4", desc: "Total_Reactive_Energy_Q4", name_fr: "Energie_reactive_Q4_totale", desc_fr: "Energie_reactive_Q4_totale" },
    #{ attr: "startEJP1", key: "start_e_j_p1", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "Start_Mobile_Peak_1", desc: "Start_Mobile_Peak_1", name_fr: "Debut_Pointe_Mobile_1", desc_fr: "Debut_Pointe_Mobile_1" },
    #{ attr: "stopEJP1", key: "stop_e_j_p1", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "End_Mobile_Peak_1", desc: "End_Mobile_Peak_1", name_fr: "Fin_Pointe_Mobile_1", desc_fr: "Fin_Pointe_Mobile_1" },
    #{ attr: "startEJP2", key: "start_e_j_p2", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "Start_Mobile_Peak_2", desc: "Start_Mobile_Peak_2", name_fr: "Debut_Pointe_Mobile_2", desc_fr: "Debut_Pointe_Mobile_2" },
    #{ attr: "stopEJP2", key: "stop_e_j_p2", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "End_Mobile_Peak_2", desc: "End_Mobile_Peak_2", name_fr: "Fin_Pointe_Mobile_2", desc_fr: "Fin_Pointe_Mobile_2" },
    #{ attr: "startEJP3", key: "start_e_j_p3", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "Start_Mobile_Peak_3", desc: "Start_Mobile_Peak_3", name_fr: "Debut_Pointe_Mobile_3", desc_fr: "Debut_Pointe_Mobile_3" },
    #{ attr: "stopEJP3", key: "stop_e_j_p3", clust: "manuSpecificGmmts", type: "date", unit: "", poll: true, tic: "AUTO", contract: "EJP", elec: "AUTO", prod: false, name: "End_Mobile_Peak_3", desc: "End_Mobile_Peak_3", name_fr: "Fin_Pointe_Mobile_3", desc_fr: "Fin_Pointe_Mobile_3" },
];

// `found.values[v]`: `()` outside the list
fn enum_value(values, v) {
    if type_of(v) == "i64" && v >= 0 && v < values.len() { values[v] } else { () }
}

// `buffer.toString()` of an octet string
fn text_of(v) {
    if type_of(v) == "array" || type_of(v) == "blob" { buffer::from(v).to_utf8() } else { v }
}

// `new Date(seconds * 1000).toLocaleString("fr-FR", { timeZone: "Europe/Paris" })`
fn french_date(seconds) {
    let iso = "";
    try {
        iso = date_local_iso(js_number(seconds) * 1000.0, "Europe/Paris");
    } catch {
        return "Invalid Date";
    }
    `${iso.sub_string(8, 2)}/${iso.sub_string(5, 2)}/${iso.sub_string(0, 4)} ${iso.sub_string(11, 8)}`
}

// ticmeterConverter
fn ticmeter_convert(msg) {
    let result = #{};
    for key in msg.data.keys() {
        let found = ();
        for item in global::DATAS {
            if item.attr == key { found = item; break; }
        }
        if found == () {
            log_warning(`Key not found: ${key}`);
            continue;
        }
        let raw = msg.data[key];
        let value = switch found.type {
            "string" => text_of(raw),
            "enum" => enum_value(found.values, raw),
            "date" => french_date(raw),
            _ => raw,
        };
        // ms to s
        if found.attr == "uptime" { value = js_number(value) / 1000.0; }
        if value != () { result[found.key] = value; }
    }
    result
}

fn fz_ticmeter(cluster) {
    #{ cluster: cluster, types: ["attributeReport", "readResponse"], convert: |msg, meta| ticmeter_convert(msg) }
}

// save_tic_elec_contract: the modes and the contract the meter sent, in the store; their
// change (or a first injected power) changes the exposes
fn save_tic_elec_contract(msg, meta) {
    let d = msg.data;
    let sent = #{};
    if d.ticMode != () { sent.tic_mode = enum_value(global::MODE_TIC, d.ticMode); }
    if d.elecMode != () { sent.elec_mode = enum_value(global::MODE_ELEC, d.elecMode); }
    if d.contractType != () { sent.contract_type = text_of(d.contractType); }
    let changed = false;
    for key in sent.keys() {
        store_put(meta, key, sent[key]);
        if store_get(meta, "sent_" + key) != sent[key] {
            store_put(meta, "sent_" + key, sent[key]);
            changed = true;
        }
    }
    if d.powerInjected != () && store_get(meta, "sent_power_injected") == () {
        store_put(meta, "sent_power_injected", true);
        changed = true;
    }
    if changed { [zcl::exposes_changed()] } else { [] }
}

// A mode of the exposes function: the option's unless AUTO, else the store's, else `fallback`
fn current(device, options, option, key, fallback) {
    let value = options[option];
    if value != () && value != "AUTO" { return js_text(value); }
    let stored = store_get(device, key);
    if stored == () { fallback } else { stored }
}

// What the exposes function finds in the attributes the meter sent, when the store has nothing
fn load_cached(device) {
    let endpoint = device.get_endpoint(1);
    if endpoint == () { return; }
    let cached = |attr| cluster_attribute_value(endpoint, "manuSpecificGmmts", attr);
    if store_get(device, "tic_mode") == () && cached.call("ticMode") != () {
        store_put(device, "tic_mode", enum_value(global::MODE_TIC, js_number(cached.call("ticMode")).to_int()));
    }
    if store_get(device, "elec_mode") == () && cached.call("elecMode") != () {
        store_put(device, "elec_mode", enum_value(global::MODE_ELEC, js_number(cached.call("elecMode")).to_int()));
    }
    if store_get(device, "contract_type") == () && cached.call("contractType") != () {
        store_put(device, "contract_type", text_of(cached.call("contractType")));
    }
    if cached.call("powerInjected") != () { store_put(device, "producer", "ON"); }
}

fn expose_of(item, translation) {
    let access = if item.poll { access::STATE_GET } else { access::STATE };
    let french = translation == global::TRANSLATION_FR;
    let name = if french { item.name_fr } else { item.name };
    let desc = if french { item.desc_fr } else { item.desc };
    switch item.type {
        "string" => e::text(name, access).with_property(item.key).with_description(desc),
        "numeric" => e::numeric(name, access).with_property(item.key).with_description(desc).with_unit(item.unit),
        "enum" => e::enum_(name, access, item.values).with_property(item.key).with_description(desc),
        "date" => e::text(name, access).with_property(item.key).with_description(desc),
        _ => e::numeric(name, access::ALL).with_property(item.key).with_description(desc).with_unit(item.unit)
            .with_value_min(item.min).with_value_max(item.max),
    }
}

fn ticmeter_exposes(device, options) {
    if is_dummy_device(device) { return []; }
    load_cached(device);
    let contract = current(device, options, "contract_type", "contract_type", "AUTO");
    let elec = current(device, options, "linky_elec", "elec_mode", "AUTO");
    // herdsman's `getValue(device, "tic_mode", "TICMeter")`: its namespace as the fallback
    let tic = current(device, options, "tic_mode", "tic_mode", "TICMeter");
    let producer = current(device, options, "producer", "producer", "OFF");
    let translation = if options.translation != () { js_text(options.translation) } else { global::TRANSLATION_FR };
    store_put(device, "contract_type", contract);
    store_put(device, "elec_mode", elec);
    store_put(device, "tic_mode", tic);
    store_put(device, "producer", producer);
    store_put(device, "translation", translation);
    let exposes = [];
    for item in global::DATAS {
        let ok = (item.contract == contract || item.contract == "AUTO")
            && (item.elec == elec || item.elec == "AUTO")
            && (item.tic == tic || item.tic == "AUTO")
            && !(item.prod && producer == "OFF");
        if ok { exposes.push(expose_of(item, translation)); }
    }
    log_debug(`Exposes ${exposes.len()} attributes`);
    exposes
}

// The items of the modes in the store; `producer` is compared with the items' booleans, so
// the producer's items never match
fn wanted(device, polled, tic, contract, elec, producer) {
    let items = [];
    for item in global::DATAS {
        if item.poll == polled && (item.tic == tic || item.tic == "AUTO")
            && (item.contract == contract || item.contract == "AUTO")
            && (item.elec == elec || item.elec == "AUTO")
            && (item.prod == producer || item.prod == false) {
            items.push(item);
        }
    }
    items
}

// initConfig: the store's value, else `value`, kept
fn init_config(device, key, value) {
    if store_get(device, key) == () { store_put(device, key, value); }
    store_get(device, key)
}

fn configure_reportings(meta) {
    let device = meta.device;
    let tic = init_config(device, "tic_mode", "AUTO");
    let contract = init_config(device, "contract_type", "AUTO");
    let elec = init_config(device, "elec_mode", "AUTO");
    let producer = init_config(device, "producer", false);
    init_config(device, "refresh_rate", 120);
    log_debug(`Configure: ${js_text(tic)} ${js_text(contract)} ${js_text(elec)} ${js_text(producer)}`);
    let actions = [];
    // the reportings configured before are switched off, without waiting for them
    let endpoint = device.get_endpoint(1);
    for r in endpoint.configured_reportings {
        actions.push(zcl::optional(zcl::report(r.cluster, r.attribute, r.min, 65535, r.change, #{ endpoint: 1, manufacturer_code: () })));
    }
    for item in wanted(device, false, tic, contract, elec, producer) {
        actions.push(zcl::attempt([zcl::ignore_status([
            zcl::report(item.clust, item.attr, 10, 600, 1, #{ endpoint: 1, manufacturer_code: () })
        ], ["UNSUPPORTED_ATTRIBUTE"])], [zcl::warn("Configure failed: {error}")]));
    }
    actions
}

// poll: the polled items of the store's modes, by cluster (sorted), 3 at a time
fn poll_reads(meta) {
    let device = meta.device;
    let contract = store_get(device, "contract_type");
    let elec = store_get(device, "elec_mode");
    let tic = store_get(device, "tic_mode");
    let producer = store_get(device, "producer");
    log_debug(`Polling: ${js_text(contract)} ${js_text(elec)} ${js_text(tic)} ${js_text(producer)}`);
    let items = wanted(device, true, tic, contract, elec, producer);
    let actions = [];
    for cluster in ["haElectricalMeasurement", "manuSpecificGmmts", "seMetering"] {
        let attrs = [];
        for item in items {
            if item.clust == cluster { attrs.push(item.attr); }
        }
        let i = 0;
        while i < attrs.len() {
            let part = attrs.extract(i, 3);
            actions.push(zcl::attempt([zcl::ignore_status([zcl::read(cluster, part, #{ endpoint: 1 })], ["UNSUPPORTED_ATTRIBUTE"])],
                [zcl::warn(`Polling Error: ${join(part, ",")} {error}`)]));
            i += 3;
        }
    }
    actions
}

// toZigbee: every item is read with /get, refresh_rate also written with /set
fn tz_items() {
    let get_only = [];
    let converters = [];
    for item in global::DATAS {
        if item.type == "read/write numeric" {
            let clust = item.clust;
            let attr = item.attr;
            converters.push(#{ key: [item.key],
                convert_set: |key, value, meta| {
                    let n = js_number(value);
                    if n < 0.0 || n > 65535.0 { throw "Value must be between 0 and 65535"; }
                    [zcl::write(clust, [[attr, value]], #{ manufacturer_code: () })]
                },
                convert_get: |key, meta| [zcl::read(clust, [attr])] });
        } else {
            get_only.push(item.key);
        }
    }
    converters.push(#{ key: get_only, convert_get: |key, meta| {
        for item in global::DATAS {
            if item.key == key { return [zcl::read(item.clust, [item.attr])]; }
        }
        []
    } });
    converters
}

device(#{
    zigbee_model: ["TICMeter"],
    model: "TICMeter",
    vendor: "GammaTroniques",
    description: "TICMeter pour Linky",
    ota: true,

    from_zigbee: [fz::meter_identification(), fz_ticmeter("manuSpecificGmmts"), fz_ticmeter("haElectricalMeasurement"), fz_ticmeter("seMetering")],
    to_zigbee: tz_items(),
    exposes: |device, options| ticmeter_exposes(device, options),

    options: [
        e::enum_("tic_mode", access::SET, ["HISTORIQUE", "STANDARD", "AUTO"]).with_description("Linky TIC communication mode. Defaults to AUTO mode. To be used in case of problem"),
        e::enum_("contract_type", access::SET, ["AUTO", "BASE", "HCHP", "EJP", "TEMPO", "PRODUCTEUR"]).with_description("Current electricity contract on Linky. Defaults to AUTO mode. Displays the correct entities. To be used in case of problem"),
        e::enum_("linky_elec", access::SET, ["MONOPHASE", "TRIPHASE", "AUTO"]).with_description("Linky electrical mode. Defaults to AUTO mode. To be used in case of problem"),
        e::binary("producer", access::SET, "ON", "OFF").with_description("Producer mode: displays electricity production indexes. Default: OFF"),
        e::binary("advanced", access::SET, "ON", "OFF").with_description("Displays all meter data. For advanced use. Default: OFF"),
        e::enum_("translation", access::SET, ["FRANCAIS", "ENGLISH"]).with_description("Language: Default French"),
    ],

    extend: [
        custom_cluster("manuSpecificGmmts", 65346, #{ "contractType": #{ id: 0, type: 66 }, "startEJP": #{ id: 1, type: 33 }, "refreshRate": #{ id: 2, type: 33 }, "tomorowColor": #{ id: 3, type: 66 }, "powerOverrun": #{ id: 4, type: 33 }, "powerOverrunA": #{ id: 5, type: 33 }, "powerOverrunB": #{ id: 6, type: 33 }, "powerOverrunC": #{ id: 7, type: 33 }, "potentialPresence": #{ id: 8, type: 35 }, "hcHours": #{ id: 9, type: 66 }, "motdetat": #{ id: 10, type: 66 }, "date": #{ id: 11, type: 39 }, "index1Dist": #{ id: 14, type: 37 }, "index2Dist": #{ id: 15, type: 37 }, "index3Dist": #{ id: 16, type: 37 }, "index4Dist": #{ id: 17, type: 37 }, "powerMaxYesterday": #{ id: 18, type: 33 }, "powerMaxYesterday1": #{ id: 19, type: 33 }, "powerMaxYesterday2": #{ id: 20, type: 33 }, "powerMaxYesterday3": #{ id: 21, type: 33 }, "powerInjected": #{ id: 22, type: 35 }, "powerMaxInjected": #{ id: 23, type: 35 }, "powerMaxInjectedYesterday": #{ id: 24, type: 35 }, "injectedLoadN": #{ id: 25, type: 33 }, "injectedLoadN_1": #{ id: 26, type: 33 }, "startEJP1": #{ id: 28, type: 39 }, "stopEJP1": #{ id: 29, type: 39 }, "startEJP2": #{ id: 30, type: 39 }, "stopEJP2": #{ id: 31, type: 39 }, "startEJP3": #{ id: 32, type: 39 }, "stopEJP3": #{ id: 33, type: 39 }, "shortMsg": #{ id: 34, type: 66 }, "ultraShortMsg": #{ id: 35, type: 66 }, "relays": #{ id: 36, type: 66 }, "currentIndex": #{ id: 37, type: 32 }, "currentTarif": #{ id: 57, type: 66 }, "calendarSupplierDay": #{ id: 38, type: 33 }, "nextSupplierCalendarDay": #{ id: 39, type: 33 }, "calendarDay": #{ id: 40, type: 66 }, "calendarDayPointe": #{ id: 41, type: 66 }, "elecMode": #{ id: 42, type: 32 }, "maxContractPower": #{ id: 43, type: 33 }, "ticMode": #{ id: 44, type: 32 }, "uptime": #{ id: 45, type: 37 }, "ticVersion": #{ id: 46, type: 66 }, "powerMaxTodayTime": #{ id: 47, type: 39 }, "powerMaxToday1Time": #{ id: 48, type: 39 }, "powerMaxToday2Time": #{ id: 49, type: 39 }, "powerMaxToday3Time": #{ id: 50, type: 39 }, "powerMaxYesterdayTime": #{ id: 51, type: 39 }, "powerMaxYesterday1Time": #{ id: 52, type: 39 }, "powerMaxYesterday2Time": #{ id: 53, type: 39 }, "powerMaxYesterday3Time": #{ id: 54, type: 39 }, "powerMaxInjectedTime": #{ id: 55, type: 39 }, "powerMaxInjectedYesterdayTime": #{ id: 56, type: 39 } }, #{ commands: #{ "refreshRate": #{ id: 0, parameters: [#{ "name": "refreshRate", "type": 33 }] }, "reboot": #{ id: 1, parameters: [#{ "name": "seq", "type": 33 }] } }, commands_response: #{ "refreshRate": #{ id: 1, parameters: [#{ "name": "seq", "type": 33 }] } } }),
        extend(#{
            options: [e::numeric("refresh_rate", access::SET).with_description("Refresh rate for static values (those with refresh buttons). Default: 120 s").with_value_min(60).with_value_max(3600)],
            poll: #{ interval: 120, option: "refresh_rate", actions: [zcl::computed(|meta| poll_reads(meta))] },
            responders: [#{ cluster: "manuSpecificGmmts", types: ["attributeReport", "readResponse"], respond: |msg, meta| save_tic_elec_contract(msg, meta) }],
        }),
    ],

    configure: [
        zcl::set_power_source("Mains (single phase)"),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 1, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::bind("manuSpecificGmmts", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("seMeterIdentification", #{ endpoint: 1 }),
        zcl::computed(|meta| configure_reportings(meta)),
    ],
});
