#ifndef NOBLE_FFI_H
#define NOBLE_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Returns the JSON schema version expected and emitted by noble_execute_json.
 */
uint32_t noble_ffi_schema_version(void);

/**
 * Returns a static NUL-terminated UTF-8 string with the noble-ffi crate version.
 * The caller MUST NOT pass this pointer to noble_free_string.
 */
const char *noble_ffi_version(void);

/**
 * Executes a versioned JSON request against noble-core and returns a newly
 * heap-allocated NUL-terminated UTF-8 JSON response string.
 *
 * Ownership contract:
 * - On all inputs (including NULL or invalid UTF-8), returns a non-NULL
 *   heap-allocated JSON string unless memory exhaustion occurs.
 * - The caller MUST release every non-NULL pointer returned by this function
 *   exactly once via noble_free_string.
 */
char *noble_execute_json(const char *request_json);

/**
 * Frees a UTF-8 string previously returned by noble_execute_json.
 * Passing NULL is a safe no-op.
 */
void noble_free_string(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* NOBLE_FFI_H */
