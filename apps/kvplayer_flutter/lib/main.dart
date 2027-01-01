import 'dart:async';
import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:media_kit/media_kit.dart';
import 'package:media_kit_video/media_kit_video.dart';

import 'core/rust_bridge.dart';
import 'theme/kv_theme.dart';
import 'ui/desktop_shell.dart';
import 'ui/mobile_shell.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  MediaKit.ensureInitialized();
  runApp(const KvPlayerApp());
}

class KvPlayerController extends ChangeNotifier {
  KvPlayerController() {
    _bridge = KvRustBridge.instance;
    _settingsPath =
        '${_bridge.configDir()}${Platform.pathSeparator}settings.json';
    _loadPrefs();

    player = Player();
    videoController = VideoController(player);

    _subs.add(player.stream.playing.listen((v) {
      isPlaying = v;
      notifyListeners();
    }));
    _subs.add(player.stream.position.listen((d) {
      position = d;
      _updateActiveSubtitle();
      notifyListeners();
    }));
    _subs.add(player.stream.duration.listen((d) {
      duration = d;
      notifyListeners();
    }));
    _subs.add(player.stream.volume.listen((v) {
      volume = (v / 100.0).clamp(0.0, 1.0);
      notifyListeners();
    }));
  }

  late final KvRustBridge _bridge;
  late final String _settingsPath;
  late final Player player;
  late final VideoController videoController;
  final List<StreamSubscription<dynamic>> _subs = [];

  bool darkMode = true;
  int accentIndex = 0;
  int activeTab = 0;
  bool showQueueDrawer = false;
  bool showInfoPanel = false;

  bool hasMedia = false;
  bool isPlaying = false;
  bool isMuted = false;
  Duration position = Duration.zero;
  Duration duration = Duration.zero;
  double volume = 0.8;
  double speed = 1.0;
  String nowPlayingTitle = 'KVPlayer 3.0.2';
  String? currentSource;
  String activeSubtitle = '';
  String statusMessage = '';

  final List<KvMediaItem> queue = [];
  int currentIndex = -1;
  final List<KvMediaItem> library = [];
  List<SubtitleCue> subtitles = const [];

  static const List<double> speedSteps = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];

  Color get accent => kKvAccents[accentIndex].color;
  bool get rustCoreActive => _bridge.isNativeLoaded;
  String get coreVersion => _bridge.coreVersion();
  String get timeDisplay =>
      '${_bridge.formatTimestamp(position.inMilliseconds / 1000.0)} / ${_bridge.formatTimestamp(duration.inMilliseconds / 1000.0)}';
  double get progress => duration.inMilliseconds > 0
      ? (position.inMilliseconds / duration.inMilliseconds).clamp(0.0, 1.0)
      : 0.0;

  void _loadPrefs() {
    final map = _bridge.loadSettings(_settingsPath);
    if (map.isEmpty) return;
    darkMode = map['theme'] != 'Light';
    final hex = (map['accent_hex'] as String?)?.toLowerCase();
    final idx = kKvAccents.indexWhere((a) => a.hex.toLowerCase() == hex);
    if (idx >= 0) accentIndex = idx;
    volume = ((map['default_volume'] as num?)?.toDouble() ?? 0.8).clamp(0.0, 1.0);
  }

  void _savePrefs() {
    _bridge.saveSettings(_settingsPath, {
      'version': 3,
      'theme': darkMode ? 'Dark' : 'Light',
      'accent_hex': kKvAccents[accentIndex].hex,
      'default_volume': volume,
      'playback_speed': speed,
    });
  }

  void setTab(int tab) {
    activeTab = tab;
    notifyListeners();
  }

  void toggleTheme() {
    darkMode = !darkMode;
    _savePrefs();
    notifyListeners();
  }

  void setAccent(int index) {
    accentIndex = index.clamp(0, kKvAccents.length - 1);
    _savePrefs();
    notifyListeners();
  }

  void toggleQueueDrawer() {
    showQueueDrawer = !showQueueDrawer;
    notifyListeners();
  }

  void toggleInfoPanel() {
    showInfoPanel = !showInfoPanel;
    notifyListeners();
  }

  void dismissStatus() {
    statusMessage = '';
    notifyListeners();
  }

  Future<void> openFile() async {
    final result = await FilePicker.platform.pickFiles(type: FileType.media);
    final path = result?.files.single.path;
    if (path == null) return;
    final item = KvMediaItem(
      source: path,
      title: File(path).uri.pathSegments.last,
      kind: 'Local',
    );
    await playItem(item, addToQueue: true);
  }

  Future<void> openStreamUrl(String url) async {
    final trimmed = url.trim();
    if (!_bridge.isValidStreamUrl(trimmed)) {
      statusMessage = 'Invalid stream URL (use http, https, rtsp, rtmp, or rtmps).';
      notifyListeners();
      return;
    }
    await playItem(
      KvMediaItem(source: trimmed, title: trimmed, kind: 'Stream'),
      addToQueue: true,
    );
  }

  Future<void> openSubtitle() async {
    final result = await FilePicker.platform.pickFiles(
      type: FileType.custom,
      allowedExtensions: ['srt', 'vtt', 'ass', 'ssa'],
    );
    final path = result?.files.single.path;
    if (path == null) return;
    try {
      final ext = path.split('.').last.toLowerCase();
      final content = await File(path).readAsString();
      subtitles = _bridge.parseSubtitle(ext, content);
      statusMessage = 'Loaded ${subtitles.length} subtitle cues.';
    } catch (e) {
      statusMessage = 'Subtitle error: $e';
    }
    notifyListeners();
  }

  Future<void> scanFolder() async {
    final dir = await FilePicker.platform.getDirectoryPath();
    if (dir == null) return;
    final items = _bridge.scanFolder(dir);
    library
      ..clear()
      ..addAll(items);
    statusMessage = 'Indexed ${items.length} media files.';
    notifyListeners();
  }

  Future<void> playItem(KvMediaItem item, {bool addToQueue = false}) async {
    if (addToQueue) {
      queue.add(item);
      currentIndex = queue.length - 1;
    }
    currentSource = item.source;
    nowPlayingTitle = item.title;
    hasMedia = true;
    activeTab = 0;
    statusMessage = '';
    notifyListeners();
    await player.open(Media(item.source));
    await player.setRate(speed);
    await player.setVolume(isMuted ? 0 : volume * 100.0);
  }

  Future<void> playQueueIndex(int index) async {
    if (index < 0 || index >= queue.length) return;
    currentIndex = index;
    await playItem(queue[index]);
  }

  Future<void> playLibraryIndex(int index) async {
    if (index < 0 || index >= library.length) return;
    await playItem(library[index], addToQueue: true);
  }

  Future<void> togglePlayPause() => player.playOrPause();

  Future<void> seekNormalized(double norm) {
    final targetMs = (norm.clamp(0.0, 1.0) * duration.inMilliseconds).round();
    return player.seek(Duration(milliseconds: targetMs));
  }

  Future<void> seekRelative(int seconds) {
    final next = position + Duration(seconds: seconds);
    final clamped = next < Duration.zero
        ? Duration.zero
        : (duration > Duration.zero && next > duration ? duration : next);
    return player.seek(clamped);
  }

  Future<void> prev() async {
    if (queue.isEmpty) return;
    currentIndex = currentIndex > 0 ? currentIndex - 1 : 0;
    await playItem(queue[currentIndex]);
  }

  Future<void> next() async {
    if (queue.isEmpty) return;
    currentIndex = (currentIndex + 1) % queue.length;
    await playItem(queue[currentIndex]);
  }

  Future<void> setVolume(double v) async {
    volume = v.clamp(0.0, 1.0);
    isMuted = volume == 0;
    await player.setVolume(volume * 100.0);
    notifyListeners();
  }

  Future<void> toggleMute() async {
    isMuted = !isMuted;
    await player.setVolume(isMuted ? 0 : volume * 100.0);
    notifyListeners();
  }

  Future<void> cycleSpeed() async {
    final cur = speedSteps.indexOf(speed);
    speed = speedSteps[(cur + 1) % speedSteps.length];
    await player.setRate(speed);
    notifyListeners();
  }

  void _updateActiveSubtitle() {
    if (subtitles.isEmpty) {
      activeSubtitle = '';
      return;
    }
    final t = position.inMilliseconds / 1000.0;
    for (final cue in subtitles) {
      if (t >= cue.startSecs && t <= cue.endSecs) {
        activeSubtitle = cue.text;
        return;
      }
    }
    activeSubtitle = '';
  }

  @override
  void dispose() {
    for (final s in _subs) {
      s.cancel();
    }
    player.dispose();
    super.dispose();
  }
}

class KvPlayerApp extends StatefulWidget {
  const KvPlayerApp({super.key});

  @override
  State<KvPlayerApp> createState() => _KvPlayerAppState();
}

class _KvPlayerAppState extends State<KvPlayerApp> {
  late final KvPlayerController _controller;

  @override
  void initState() {
    super.initState();
    _controller = KvPlayerController();
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _controller,
      builder: (context, _) {
        return MaterialApp(
          title: 'KVPlayer 3.0.2',
          debugShowCheckedModeBanner: false,
          theme: buildKvTheme(dark: _controller.darkMode, accent: _controller.accent),
          home: LayoutBuilder(
            builder: (context, constraints) {
              final isMobile = Platform.isAndroid ||
                  Platform.isIOS ||
                  constraints.maxWidth < 740;
              return isMobile
                  ? MobileShell(controller: _controller)
                  : DesktopShell(controller: _controller);
            },
          ),
        );
      },
    );
  }
}
