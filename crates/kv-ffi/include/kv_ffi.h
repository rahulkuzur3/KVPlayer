#ifndef KV_FFI_H
#define KV_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

char *kv_version(void);
char *kv_platform_name(void);
char *kv_config_dir(void);
char *kv_format_timestamp(double seconds);
char *kv_validate_stream_url(const char *url);
char *kv_parse_subtitle(const char *format, const char *content);
char *kv_parse_m3u(const char *name, const char *content);
char *kv_scan_folder(const char *dir_path);
char *kv_load_settings(const char *path);
int32_t kv_save_settings(const char *path, const char *json);
void kv_free_string(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* KV_FFI_H */
