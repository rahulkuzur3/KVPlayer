import 'dart:convert';
import 'dart:ffi' as ffi;
import 'dart:io';

import 'package:ffi/ffi.dart';

typedef _KvNoArgC = ffi.Pointer<Utf8> Function();
typedef _KvNoArgDart = ffi.Pointer<Utf8> Function();

typedef _KvDoubleC = ffi.Pointer<Utf8> Function(ffi.Double);
typedef _KvDoubleDart = ffi.Pointer<Utf8> Function(double);

typedef _KvStr1C = ffi.Pointer<Utf8> Function(ffi.Pointer<Utf8>);
typedef _KvStr1Dart = ffi.Pointer<Utf8> Function(ffi.Pointer<Utf8>);

typedef _KvStr2C = ffi.Pointer<Utf8> Function(
    ffi.Pointer<Utf8>, ffi.Pointer<Utf8>);
typedef _KvStr2Dart = ffi.Pointer<Utf8> Function(
    ffi.Pointer<Utf8>, ffi.Pointer<Utf8>);

typedef _KvSaveC = ffi.Int32 Function(ffi.Pointer<Utf8>, ffi.Pointer<Utf8>);
typedef _KvSaveDart = int Function(ffi.Pointer<Utf8>, ffi.Pointer<Utf8>);

typedef _KvFreeC = ffi.Void Function(ffi.Pointer<Utf8>);
typedef _KvFreeDart = void Function(ffi.Pointer<Utf8>);

class SubtitleCue {
  const SubtitleCue({
    required this.startSecs,
    required this.endSecs,
    required this.text,
  });

  final double startSecs;
  final double endSecs;
  final String text;

  factory SubtitleCue.fromJson(Map<String, dynamic> json) => SubtitleCue(
        startSecs: (json['start_secs'] as num?)?.toDouble() ?? 0.0,
        endSecs: (json['end_secs'] as num?)?.toDouble() ?? 0.0,
        text: (json['text'] as String?) ?? '',
      );
}

class KvMediaItem {
  const KvMediaItem({
    required this.source,
    required this.title,
    required this.kind,
    this.durationSecs = 0.0,
  });

  final String source;
  final String title;
  final String kind;
  final double durationSecs;

  factory KvMediaItem.fromJson(Map<String, dynamic> json) => KvMediaItem(
        source: (json['source'] as String?) ?? '',
        title: (json['title'] as String?) ?? 'Untitled',
        kind: (json['kind'] as String?) ?? 'Unknown',
        durationSecs: (json['duration_secs'] as num?)?.toDouble() ?? 0.0,
      );
}

/// Dart FFI bridge to KVPlayer's native Rust core (`kv-ffi`).
/// Falls back gracefully if the native shared library is unavailable (e.g., widget tests).
class KvRustBridge {
  KvRustBridge._() {
    _tryLoad();
  }

  static final KvRustBridge instance = KvRustBridge._();

  ffi.DynamicLibrary? _lib;
  _KvNoArgDart? _version;
  _KvNoArgDart? _platformName;
  _KvNoArgDart? _configDir;
  _KvDoubleDart? _formatTimestamp;
  _KvStr1Dart? _validateStreamUrl;
  _KvStr2Dart? _parseSubtitle;
  _KvStr2Dart? _parseM3u;
  _KvStr1Dart? _scanFolder;
  _KvStr1Dart? _loadSettings;
  _KvSaveDart? _saveSettings;
  _KvFreeDart? _freeString;

  bool get isNativeLoaded => _lib != null;

  void _tryLoad() {
    final candidates = <String>[
      if (Platform.isAndroid) 'libkv_ffi.so',
      if (Platform.isLinux) ...[
        'libkv_ffi.so',
        '${File(Platform.resolvedExecutable).parent.path}/lib/libkv_ffi.so',
      ],
      if (Platform.isWindows) ...[
        'kv_ffi.dll',
        '${File(Platform.resolvedExecutable).parent.path}\\kv_ffi.dll',
      ],
      if (Platform.isMacOS) ...[
        'libkv_ffi.dylib',
        '${File(Platform.resolvedExecutable).parent.path}/../Frameworks/libkv_ffi.dylib',
      ],
    ];

    for (final name in candidates) {
      try {
        final lib = ffi.DynamicLibrary.open(name);
        _version = lib.lookupFunction<_KvNoArgC, _KvNoArgDart>('kv_version');
        _platformName =
            lib.lookupFunction<_KvNoArgC, _KvNoArgDart>('kv_platform_name');
        _configDir =
            lib.lookupFunction<_KvNoArgC, _KvNoArgDart>('kv_config_dir');
        _formatTimestamp = lib
            .lookupFunction<_KvDoubleC, _KvDoubleDart>('kv_format_timestamp');
        _validateStreamUrl = lib
            .lookupFunction<_KvStr1C, _KvStr1Dart>('kv_validate_stream_url');
        _parseSubtitle =
            lib.lookupFunction<_KvStr2C, _KvStr2Dart>('kv_parse_subtitle');
        _parseM3u = lib.lookupFunction<_KvStr2C, _KvStr2Dart>('kv_parse_m3u');
        _scanFolder =
            lib.lookupFunction<_KvStr1C, _KvStr1Dart>('kv_scan_folder');
        _loadSettings =
            lib.lookupFunction<_KvStr1C, _KvStr1Dart>('kv_load_settings');
        _saveSettings =
            lib.lookupFunction<_KvSaveC, _KvSaveDart>('kv_save_settings');
        _freeString =
            lib.lookupFunction<_KvFreeC, _KvFreeDart>('kv_free_string');
        _lib = lib;
        return;
      } catch (_) {
        // Try next candidate
      }
    }
  }

  String _take(ffi.Pointer<Utf8> ptr) {
    if (ptr == ffi.nullptr) return '';
    try {
      return ptr.toDartString();
    } finally {
      _freeString?.call(ptr);
    }
  }

  String coreVersion() => _version != null ? _take(_version!()) : '3.0.2';

  String platformName() =>
      _platformName != null ? _take(_platformName!()) : Platform.operatingSystem;

  String configDir() => _configDir != null ? _take(_configDir!()) : '.';

  String formatTimestamp(double seconds) {
    if (_formatTimestamp != null) {
      return _take(_formatTimestamp!(seconds));
    }
    final total = seconds.isFinite && seconds > 0 ? seconds.floor() : 0;
    final h = total ~/ 3600;
    final m = (total % 3600) ~/ 60;
    final s = total % 60;
    final mm = m.toString().padLeft(2, '0');
    final ss = s.toString().padLeft(2, '0');
    return h > 0 ? '${h.toString().padLeft(2, '0')}:$mm:$ss' : '$mm:$ss';
  }

  bool isValidStreamUrl(String url) {
    if (_validateStreamUrl == null) {
      return RegExp(r'^(https?|rtsp|rtmps?)://[^\s/]+', caseSensitive: false)
          .hasMatch(url.trim());
    }
    final ptr = url.toNativeUtf8();
    try {
      final json = jsonDecode(_take(_validateStreamUrl!(ptr)))
          as Map<String, dynamic>;
      return json['ok'] == true;
    } catch (_) {
      return false;
    } finally {
      malloc.free(ptr);
    }
  }

  List<SubtitleCue> parseSubtitle(String format, String content) {
    if (_parseSubtitle == null) return const [];
    final f = format.toNativeUtf8();
    final c = content.toNativeUtf8();
    try {
      final raw = jsonDecode(_take(_parseSubtitle!(f, c))) as List<dynamic>;
      return raw
          .whereType<Map<String, dynamic>>()
          .map(SubtitleCue.fromJson)
          .toList();
    } catch (_) {
      return const [];
    } finally {
      malloc.free(f);
      malloc.free(c);
    }
  }

  List<KvMediaItem> parseM3u(String name, String content) {
    if (_parseM3u == null) return const [];
    final n = name.toNativeUtf8();
    final c = content.toNativeUtf8();
    try {
      final json =
          jsonDecode(_take(_parseM3u!(n, c))) as Map<String, dynamic>;
      final items = (json['items'] as List<dynamic>?) ?? const [];
      return items
          .whereType<Map<String, dynamic>>()
          .map(KvMediaItem.fromJson)
          .toList();
    } catch (_) {
      return const [];
    } finally {
      malloc.free(n);
      malloc.free(c);
    }
  }

  List<KvMediaItem> scanFolder(String path) {
    if (_scanFolder == null) return const [];
    final p = path.toNativeUtf8();
    try {
      final raw = jsonDecode(_take(_scanFolder!(p))) as List<dynamic>;
      return raw
          .whereType<Map<String, dynamic>>()
          .map(KvMediaItem.fromJson)
          .toList();
    } catch (_) {
      return const [];
    } finally {
      malloc.free(p);
    }
  }

  Map<String, dynamic> loadSettings(String path) {
    if (_loadSettings == null) return const {};
    final p = path.toNativeUtf8();
    try {
      return jsonDecode(_take(_loadSettings!(p))) as Map<String, dynamic>;
    } catch (_) {
      return const {};
    } finally {
      malloc.free(p);
    }
  }

  bool saveSettings(String path, Map<String, dynamic> settings) {
    if (_saveSettings == null) return false;
    final p = path.toNativeUtf8();
    final j = jsonEncode(settings).toNativeUtf8();
    try {
      return _saveSettings!(p, j) == 0;
    } finally {
      malloc.free(p);
      malloc.free(j);
    }
  }
}
