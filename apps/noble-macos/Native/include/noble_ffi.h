#ifndef NOBLE_FFI_H
#define NOBLE_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

uint32_t noble_ffi_schema_version(void);
const char *noble_ffi_version(void);
char *noble_execute_json(const char *request_json);
void noble_free_string(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* NOBLE_FFI_H */
