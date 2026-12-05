export const SUPPORTED_SCHEMA_VERSION = 1;

function parseJsonObject(rawText, kind) {
    let data;
    try {
        data = JSON.parse(rawText);
    } catch (err) {
        throw new Error(`Invalid JSON from noble (${kind}): ${err.message}`);
    }
    if (typeof data !== 'object' || data === null || Array.isArray(data)) {
        throw new Error(`Unexpected JSON root type for ${kind}`);
    }
    if (data.schema_version !== SUPPORTED_SCHEMA_VERSION) {
        throw new Error(
            `Incompatible noble JSON schema_version: ${String(data.schema_version)} (expected ${SUPPORTED_SCHEMA_VERSION})`
        );
    }
    return data;
}

export function validateTodayPayload(rawText) {
    const data = parseJsonObject(rawText, 'today');
    const requiredStrings = ['panel_label', 'ethiopian', 'ethiopian_formatted', 'gregorian'];
    for (const key of requiredStrings) {
        if (typeof data[key] !== 'string') {
            throw new Error(`Missing or invalid string field '${key}' in today payload`);
        }
    }
    if (typeof data.config !== 'object' || data.config === null) {
        throw new Error("Missing 'config' object in today payload");
    }
    if (!Array.isArray(data.holidays_today) || !Array.isArray(data.fasting)) {
        throw new Error("Invalid holiday/fasting arrays in today payload");
    }
    return data;
}

export function validateMonthPayload(rawText) {
    const data = parseJsonObject(rawText, 'month');
    if (!Number.isInteger(data.year) || !Number.isInteger(data.month)) {
        throw new Error('Missing integer year/month in month payload');
    }
    if (typeof data.title !== 'string') {
        throw new Error("Missing 'title' in month payload");
    }
    if (!Array.isArray(data.weekdays) || data.weekdays.length !== 7) {
        throw new Error('Expected 7 weekday headers in month payload');
    }
    if (
        !Number.isInteger(data.leading_empty_days) ||
        data.leading_empty_days < 0 ||
        data.leading_empty_days > 6
    ) {
        throw new Error('Invalid leading_empty_days in month payload');
    }
    if (!Array.isArray(data.days) || data.days.length < 5 || data.days.length > 30) {
        throw new Error('Invalid days array in month payload');
    }
    return data;
}
