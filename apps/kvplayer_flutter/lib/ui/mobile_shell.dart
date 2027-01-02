import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:media_kit_video/media_kit_video.dart';

import '../core/rust_bridge.dart';
import '../main.dart';
import '../theme/kv_theme.dart';
import 'about_developer_card.dart';

const Set<String> _kVideoExts = {
  'mp4', 'mkv', 'avi', 'mov', 'webm', 'flv', 'wmv', 'm4v', 'ts', 'mts', 'm2ts',
  'mpg', 'mpeg', 'ogv', '3gp',
};

class MobileShell extends StatefulWidget {
  const MobileShell({super.key, required this.controller});

  final KvPlayerController controller;

  @override
  State<MobileShell> createState() => _MobileShellState();
}

class _MobileShellState extends State<MobileShell> {
  bool _showHud = true;
  bool _isScanning = false;
  String _searchQuery = '';
  String? _selectedFolder;
  final List<_LocalVideo> _phoneVideos = [];

  KvPlayerController get c => widget.controller;

  @override
  void initState() {
    super.initState();
    if (Platform.isAndroid) {
      _scanPhoneVideos();
    }
  }

  Future<void> _scanPhoneVideos() async {
    if (_isScanning) return;
    setState(() => _isScanning = true);
    final seen = <String>{};
    final found = <_LocalVideo>[];

    const roots = [
      '/storage/emulated/0/Movies',
      '/storage/emulated/0/DCIM',
      '/storage/emulated/0/Download',
      '/storage/emulated/0/Videos',
      '/sdcard/Movies',
      '/sdcard/DCIM',
      '/sdcard/Download',
    ];

    for (final rootPath in roots) {
      final dir = Directory(rootPath);
      if (!dir.existsSync()) continue;
      try {
        await for (final entity in dir.list(recursive: true, followLinks: false)) {
          if (entity is! File) continue;
          final path = entity.path;
          if (seen.contains(path)) continue;
          final dot = path.lastIndexOf('.');
          if (dot < 0) continue;
          final ext = path.substring(dot + 1).toLowerCase();
          if (!_kVideoExts.contains(ext)) continue;
          seen.add(path);
          int sizeBytes = 0;
          try {
            sizeBytes = entity.lengthSync();
          } catch (_) {}
          found.add(_LocalVideo(
            path: path,
            name: entity.uri.pathSegments.last,
            ext: ext.toUpperCase(),
            sizeBytes: sizeBytes,
          ));
        }
      } catch (_) {
        // Permission denied or unreadable folder; skip safely
      }
    }

    found.sort((a, b) => a.name.toLowerCase().compareTo(b.name.toLowerCase()));
    if (!mounted) return;
    setState(() {
      _phoneVideos
        ..clear()
        ..addAll(found);
      _isScanning = false;
    });
  }

  void _toggleOrientation() {
    final isLandscape =
        MediaQuery.of(context).orientation == Orientation.landscape;
    if (isLandscape) {
      SystemChrome.setPreferredOrientations([
        DeviceOrientation.portraitUp,
        DeviceOrientation.portraitDown,
      ]);
      SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge);
    } else {
      SystemChrome.setPreferredOrientations([
        DeviceOrientation.landscapeLeft,
        DeviceOrientation.landscapeRight,
      ]);
      SystemChrome.setEnabledSystemUIMode(SystemUiMode.immersiveSticky);
    }
  }

  void _exitPlayerToFiles() {
    SystemChrome.setPreferredOrientations(DeviceOrientation.values);
    SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge);
    c.setTab(1);
  }

  String _formatSize(int bytes) {
    if (bytes <= 0) return '';
    if (bytes >= 1024 * 1024 * 1024) {
      return '${(bytes / (1024 * 1024 * 1024)).toStringAsFixed(1)} GB';
    }
    if (bytes >= 1024 * 1024) {
      return '${(bytes / (1024 * 1024)).toStringAsFixed(1)} MB';
    }
    return '${(bytes / 1024).round()} KB';
  }

  @override
  Widget build(BuildContext context) {
    final cs = Theme.of(context).colorScheme;
    final isLandscape =
        MediaQuery.of(context).orientation == Orientation.landscape;
    // Hide bottom navigation bar when actively watching a video on Play tab!
    final hideBottomNav = c.activeTab == 0 && c.hasMedia;

    return Scaffold(
      body: SafeArea(
        top: !hideBottomNav,
        bottom: !hideBottomNav,
        child: Column(
          children: [
            if (c.statusMessage.isNotEmpty && !hideBottomNav)
              Material(
                color: cs.primary.withValues(alpha: 0.16),
                child: Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                  child: Row(
                    children: [
                      Expanded(
                        child: Text(c.statusMessage, style: const TextStyle(fontSize: 12)),
                      ),
                      IconButton(
                        visualDensity: VisualDensity.compact,
                        icon: const Icon(Icons.close_rounded, size: 18),
                        onPressed: c.dismissStatus,
                      ),
                    ],
                  ),
                ),
              ),
            Expanded(
              child: AnimatedSwitcher(
                duration: const Duration(milliseconds: 220),
                switchInCurve: Curves.easeOutCubic,
                child: KeyedSubtree(
                  key: ValueKey(c.activeTab),
                  child: switch (c.activeTab) {
                    0 => _buildPlayer(context, isLandscape),
                    1 => _buildVideoFileManager(context),
                    2 => _buildQueue(context),
                    _ => _buildSettings(context),
                  },
                ),
              ),
            ),
          ],
        ),
      ),
      bottomNavigationBar: hideBottomNav
          ? null
          : NavigationBar(
              selectedIndex: c.activeTab,
              onDestinationSelected: c.setTab,
              destinations: const [
                NavigationDestination(
                  icon: Icon(Icons.play_circle_outline_rounded),
                  selectedIcon: Icon(Icons.play_circle_rounded),
                  label: 'Play',
                ),
                NavigationDestination(
                  icon: Icon(Icons.video_collection_outlined),
                  selectedIcon: Icon(Icons.video_collection_rounded),
                  label: 'Videos',
                ),
                NavigationDestination(
                  icon: Icon(Icons.queue_music_outlined),
                  selectedIcon: Icon(Icons.queue_music_rounded),
                  label: 'Queue',
                ),
                NavigationDestination(
                  icon: Icon(Icons.tune_rounded),
                  selectedIcon: Icon(Icons.tune_rounded),
                  label: 'Settings',
                ),
              ],
            ),
    );
  }

  Widget _buildPlayer(BuildContext context, bool isLandscape) {
    final cs = Theme.of(context).colorScheme;
    return Container(
      color: Colors.black,
      child: Stack(
        fit: StackFit.expand,
        children: [
          if (c.hasMedia)
            GestureDetector(
              onTap: () => setState(() => _showHud = !_showHud),
              child: Video(controller: c.videoController, controls: NoVideoControls),
            )
          else
            Padding(
              padding: const EdgeInsets.all(28),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  const KvLogo(size: 86, borderRadius: 24),
                  const SizedBox(height: 18),
                  const Text(
                    'KVPlayer 3.0.2',
                    style: TextStyle(
                      color: Colors.white,
                      fontSize: 30,
                      fontWeight: FontWeight.w800,
                    ),
                  ),
                  const SizedBox(height: 8),
                  const Text(
                    'Rust Core + Flutter · Smooth & Private.',
                    textAlign: TextAlign.center,
                    style: TextStyle(color: Color(0xFF94A3B8), fontSize: 14),
                  ),
                  const SizedBox(height: 28),
                  SizedBox(
                    width: double.infinity,
                    height: 50,
                    child: FilledButton.icon(
                      onPressed: () {
                        c.setTab(1);
                        _scanPhoneVideos();
                      },
                      icon: const Icon(Icons.video_collection_rounded),
                      label: const Text('Browse Phone Videos', style: TextStyle(fontSize: 15)),
                    ),
                  ),
                  const SizedBox(height: 12),
                  SizedBox(
                    width: double.infinity,
                    height: 50,
                    child: OutlinedButton.icon(
                      onPressed: c.openFile,
                      icon: const Icon(Icons.folder_open_rounded),
                      label: const Text('Open Any File', style: TextStyle(fontSize: 15)),
                    ),
                  ),
                ],
              ),
            ),

          // Smooth fading Top Overlay HUD
          if (c.hasMedia)
            Positioned(
              top: 0,
              left: 0,
              right: 0,
              child: IgnorePointer(
                ignoring: !_showHud,
                child: AnimatedOpacity(
                  opacity: _showHud ? 1.0 : 0.0,
                  duration: const Duration(milliseconds: 200),
                  child: Container(
                    padding: EdgeInsets.fromLTRB(
                      isLandscape ? 16 : 8,
                      isLandscape ? 10 : 32,
                      isLandscape ? 16 : 8,
                      10,
                    ),
                    decoration: const BoxDecoration(
                      gradient: LinearGradient(
                        begin: Alignment.topCenter,
                        end: Alignment.bottomCenter,
                        colors: [Color(0xD9000000), Colors.transparent],
                      ),
                    ),
                    child: Row(
                      children: [
                        IconButton(
                          tooltip: 'Back to Videos',
                          icon: const Icon(Icons.arrow_back_ios_new_rounded, color: Colors.white),
                          onPressed: _exitPlayerToFiles,
                        ),
                        Expanded(
                          child: Text(
                            c.nowPlayingTitle,
                            overflow: TextOverflow.ellipsis,
                            style: const TextStyle(
                              color: Colors.white,
                              fontSize: 15,
                              fontWeight: FontWeight.w700,
                            ),
                          ),
                        ),
                        IconButton(
                          tooltip: 'Subtitles',
                          icon: const Icon(Icons.subtitles_rounded, color: Colors.white),
                          onPressed: c.openSubtitle,
                        ),
                        IconButton(
                          tooltip: 'Speed',
                          icon: const Icon(Icons.speed_rounded, color: Colors.white),
                          onPressed: c.cycleSpeed,
                        ),
                        IconButton(
                          tooltip: isLandscape ? 'Portrait' : 'Landscape',
                          icon: Icon(
                            isLandscape
                                ? Icons.stay_current_portrait_rounded
                                : Icons.stay_current_landscape_rounded,
                            color: Colors.white,
                          ),
                          onPressed: _toggleOrientation,
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),

          // Subtitle Overlay
          if (c.activeSubtitle.isNotEmpty)
            Positioned(
              left: isLandscape ? 60 : 16,
              right: isLandscape ? 60 : 16,
              bottom: _showHud ? (isLandscape ? 88 : 158) : 24,
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.78),
                  borderRadius: BorderRadius.circular(10),
                ),
                child: Text(
                  c.activeSubtitle,
                  textAlign: TextAlign.center,
                  style: TextStyle(
                    color: Colors.white,
                    fontSize: isLandscape ? 17 : 15,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
            ),

          // Smooth fading Bottom Overlay HUD (adapts cleanly for Landscape vs Portrait!)
          if (c.hasMedia)
            Positioned(
              bottom: 0,
              left: 0,
              right: 0,
              child: IgnorePointer(
                ignoring: !_showHud,
                child: AnimatedOpacity(
                  opacity: _showHud ? 1.0 : 0.0,
                  duration: const Duration(milliseconds: 200),
                  child: Container(
                    padding: EdgeInsets.fromLTRB(
                      isLandscape ? 20 : 14,
                      12,
                      isLandscape ? 20 : 14,
                      isLandscape ? 12 : 20,
                    ),
                    decoration: const BoxDecoration(
                      gradient: LinearGradient(
                        begin: Alignment.bottomCenter,
                        end: Alignment.topCenter,
                        colors: [Color(0xE6000000), Colors.transparent],
                      ),
                    ),
                    child: isLandscape
                        ? Row(
                            children: [
                              IconButton(
                                icon: Icon(
                                  c.isPlaying
                                      ? Icons.pause_circle_filled_rounded
                                      : Icons.play_circle_filled_rounded,
                                  color: cs.primary,
                                  size: 38,
                                ),
                                onPressed: c.togglePlayPause,
                              ),
                              IconButton(
                                icon: const Icon(Icons.replay_10_rounded, color: Colors.white),
                                onPressed: () => c.seekRelative(-10),
                              ),
                              Expanded(
                                child: Slider(
                                  value: c.progress,
                                  onChanged: c.seekNormalized,
                                ),
                              ),
                              Text(
                                c.timeDisplay,
                                style: const TextStyle(color: Colors.white, fontSize: 12),
                              ),
                              IconButton(
                                icon: const Icon(Icons.forward_10_rounded, color: Colors.white),
                                onPressed: () => c.seekRelative(10),
                              ),
                              IconButton(
                                icon: Icon(
                                  c.isMuted ? Icons.volume_off_rounded : Icons.volume_up_rounded,
                                  color: Colors.white,
                                ),
                                onPressed: c.toggleMute,
                              ),
                            ],
                          )
                        : Column(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Slider(value: c.progress, onChanged: c.seekNormalized),
                              Row(
                                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                                children: [
                                  Text(
                                    c.timeDisplay,
                                    style: const TextStyle(color: Colors.white70, fontSize: 12),
                                  ),
                                  Text(
                                    '${c.speed}×',
                                    style: const TextStyle(
                                      color: Colors.white,
                                      fontSize: 12,
                                      fontWeight: FontWeight.w700,
                                    ),
                                  ),
                                ],
                              ),
                              const SizedBox(height: 6),
                              Row(
                                mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                                children: [
                                  IconButton(
                                    iconSize: 30,
                                    icon: const Icon(Icons.skip_previous_rounded, color: Colors.white),
                                    onPressed: c.prev,
                                  ),
                                  IconButton(
                                    iconSize: 30,
                                    icon: const Icon(Icons.replay_10_rounded, color: Colors.white),
                                    onPressed: () => c.seekRelative(-10),
                                  ),
                                  FilledButton(
                                    style: FilledButton.styleFrom(
                                      shape: const CircleBorder(),
                                      padding: const EdgeInsets.all(16),
                                    ),
                                    onPressed: c.togglePlayPause,
                                    child: Icon(
                                      c.isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded,
                                      size: 32,
                                    ),
                                  ),
                                  IconButton(
                                    iconSize: 30,
                                    icon: const Icon(Icons.forward_10_rounded, color: Colors.white),
                                    onPressed: () => c.seekRelative(10),
                                  ),
                                  IconButton(
                                    iconSize: 30,
                                    icon: const Icon(Icons.skip_next_rounded, color: Colors.white),
                                    onPressed: c.next,
                                  ),
                                ],
                              ),
                            ],
                          ),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }

  /// MX Player-style folder-first Video File Manager.
  Widget _buildVideoFileManager(BuildContext context) {
    final cs = Theme.of(context).colorScheme;
    final query = _searchQuery.trim().toLowerCase();

    final folders = <String, List<_LocalVideo>>{};
    for (final v in _phoneVideos) {
      final slash = v.path.lastIndexOf('/');
      final folderPath = slash > 0 ? v.path.substring(0, slash) : '/';
      folders.putIfAbsent(folderPath, () => []).add(v);
    }
    final sortedFolderPaths = folders.keys.toList()
      ..sort((a, b) => a.toLowerCase().compareTo(b.toLowerCase()));

    final showingFolder =
        _selectedFolder != null && folders.containsKey(_selectedFolder);
    final headerTitle = showingFolder
        ? (_selectedFolder!.split('/').where((s) => s.isNotEmpty).lastOrNull ??
            'Videos')
        : 'Folders';

    final filteredVideos = showingFolder
        ? folders[_selectedFolder!]!
            .where((v) => query.isEmpty || v.name.toLowerCase().contains(query))
            .toList()
        : (query.isEmpty
            ? const <_LocalVideo>[]
            : _phoneVideos
                .where((v) => v.name.toLowerCase().contains(query))
                .toList());

    final filteredFolders = showingFolder || query.isNotEmpty
        ? const <String>[]
        : sortedFolderPaths;

    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(12, 12, 16, 8),
          child: Row(
            children: [
              if (showingFolder)
                IconButton(
                  tooltip: 'Back to Folders',
                  icon: const Icon(Icons.arrow_back_ios_new_rounded, size: 20),
                  onPressed: () => setState(() {
                    _selectedFolder = null;
                    _searchQuery = '';
                  }),
                ),
              Expanded(
                child: Text(
                  headerTitle,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                      fontSize: 23, fontWeight: FontWeight.w800),
                ),
              ),
              IconButton(
                tooltip: 'Refresh',
                onPressed: _scanPhoneVideos,
                icon: const Icon(Icons.refresh_rounded),
              ),
              FilledButton.tonalIcon(
                onPressed: c.openFile,
                icon: const Icon(Icons.folder_open_rounded, size: 18),
                label: const Text('Pick'),
              ),
            ],
          ),
        ),
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
          child: TextField(
            decoration: InputDecoration(
              hintText:
                  showingFolder ? 'Search in folder…' : 'Search all videos…',
              prefixIcon: const Icon(Icons.search_rounded),
              filled: true,
              isDense: true,
              border: OutlineInputBorder(
                borderRadius: BorderRadius.circular(14),
                borderSide: BorderSide.none,
              ),
            ),
            onChanged: (v) => setState(() => _searchQuery = v),
          ),
        ),
        const SizedBox(height: 6),
        Expanded(
          child: _isScanning
              ? const Center(child: CircularProgressIndicator())
              : (filteredFolders.isEmpty && filteredVideos.isEmpty)
                  ? Center(
                      child: Padding(
                        padding: const EdgeInsets.all(24),
                        child: Column(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Icon(Icons.folder_copy_outlined,
                                size: 48, color: cs.primary),
                            const SizedBox(height: 10),
                            const Text(
                              'No video folders found.',
                              style: TextStyle(fontWeight: FontWeight.w600),
                            ),
                            const SizedBox(height: 6),
                            const Text(
                              'Tap Pick to open any video from your phone.',
                              textAlign: TextAlign.center,
                              style:
                                  TextStyle(color: Colors.grey, fontSize: 12),
                            ),
                            const SizedBox(height: 14),
                            FilledButton.icon(
                              onPressed: c.scanFolder,
                              icon: const Icon(Icons.create_new_folder_rounded),
                              label: const Text('Choose Folder'),
                            ),
                          ],
                        ),
                      ),
                    )
                  : filteredFolders.isNotEmpty
                      ? ListView.separated(
                          padding: const EdgeInsets.fromLTRB(16, 4, 16, 16),
                          itemCount: filteredFolders.length,
                          separatorBuilder: (_, __) =>
                              const SizedBox(height: 8),
                          itemBuilder: (_, i) {
                            final path = filteredFolders[i];
                            final name = path
                                    .split('/')
                                    .where((s) => s.isNotEmpty)
                                    .lastOrNull ??
                                path;
                            final count = folders[path]!.length;
                            return Card(
                              child: ListTile(
                                contentPadding: const EdgeInsets.symmetric(
                                    horizontal: 14, vertical: 8),
                                leading: Container(
                                  width: 48,
                                  height: 44,
                                  decoration: BoxDecoration(
                                    color: cs.primary.withValues(alpha: 0.16),
                                    borderRadius: BorderRadius.circular(12),
                                  ),
                                  child: Icon(Icons.folder_rounded,
                                      color: cs.primary, size: 28),
                                ),
                                title: Text(
                                  name,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: const TextStyle(
                                    fontWeight: FontWeight.w700,
                                    fontSize: 15,
                                  ),
                                ),
                                subtitle: Text(
                                  '$count ${count == 1 ? "video" : "videos"}',
                                  style: const TextStyle(
                                      fontSize: 12, color: Colors.grey),
                                ),
                                trailing:
                                    const Icon(Icons.chevron_right_rounded),
                                onTap: () => setState(() {
                                  _selectedFolder = path;
                                  _searchQuery = '';
                                }),
                              ),
                            );
                          },
                        )
                      : ListView.separated(
                          padding: const EdgeInsets.fromLTRB(16, 4, 16, 16),
                          itemCount: filteredVideos.length,
                          separatorBuilder: (_, __) =>
                              const SizedBox(height: 8),
                          itemBuilder: (_, i) {
                            final v = filteredVideos[i];
                            return Card(
                              child: ListTile(
                                contentPadding: const EdgeInsets.symmetric(
                                    horizontal: 14, vertical: 6),
                                leading: Container(
                                  width: 48,
                                  height: 40,
                                  decoration: BoxDecoration(
                                    color: cs.primary.withValues(alpha: 0.16),
                                    borderRadius: BorderRadius.circular(10),
                                  ),
                                  alignment: Alignment.center,
                                  child: Text(
                                    v.ext,
                                    style: TextStyle(
                                      color: cs.primary,
                                      fontSize: 10,
                                      fontWeight: FontWeight.w800,
                                    ),
                                  ),
                                ),
                                title: Text(
                                  v.name,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: const TextStyle(
                                      fontWeight: FontWeight.w600),
                                ),
                                subtitle: Text(
                                  _formatSize(v.sizeBytes),
                                  style: const TextStyle(
                                      fontSize: 11, color: Colors.grey),
                                ),
                                trailing: const Icon(Icons.play_arrow_rounded),
                                onTap: () => c.playItem(
                                  KvMediaItem(
                                    source: v.path,
                                    title: v.name,
                                    kind: 'Video',
                                  ),
                                  addToQueue: true,
                                ),
                              ),
                            );
                          },
                        ),
        ),
      ],
    );
  }

  Widget _buildQueue(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        const Text('Queue', style: TextStyle(fontSize: 24, fontWeight: FontWeight.w800)),
        const SizedBox(height: 12),
        if (c.queue.isEmpty)
          const Padding(
            padding: EdgeInsets.only(top: 40),
            child: Center(child: Text('Queue is empty.')),
          ),
        for (int i = 0; i < c.queue.length; i++)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Card(
              child: ListTile(
                selected: i == c.currentIndex,
                leading: Icon(i == c.currentIndex
                    ? Icons.graphic_eq_rounded
                    : Icons.movie_creation_outlined),
                title: Text(c.queue[i].title, overflow: TextOverflow.ellipsis),
                subtitle: Text(c.queue[i].kind),
                onTap: () => c.playQueueIndex(i),
              ),
            ),
          ),
      ],
    );
  }

  Widget _buildSettings(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        const Text('Settings', style: TextStyle(fontSize: 24, fontWeight: FontWeight.w800)),
        const SizedBox(height: 12),
        Card(
          child: SwitchListTile(
            title: const Text('Dark Mode', style: TextStyle(fontWeight: FontWeight.w600)),
            value: c.darkMode,
            onChanged: (_) => c.toggleTheme(),
          ),
        ),
        const SizedBox(height: 10),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const Text('Accent Color', style: TextStyle(fontWeight: FontWeight.w700)),
                const SizedBox(height: 12),
                Wrap(
                  spacing: 14,
                  children: [
                    for (int i = 0; i < kKvAccents.length; i++)
                      GestureDetector(
                        onTap: () => c.setAccent(i),
                        child: Container(
                          width: 34,
                          height: 34,
                          decoration: BoxDecoration(
                            color: kKvAccents[i].color,
                            shape: BoxShape.circle,
                            border: c.accentIndex == i
                                ? Border.all(
                                    color: Theme.of(context).colorScheme.onSurface,
                                    width: 3,
                                  )
                                : null,
                          ),
                        ),
                      ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 10),
        AboutDeveloperCard(
          version: c.coreVersion,
          rustCoreActive: c.rustCoreActive,
        ),
      ],
    );
  }
}

class _LocalVideo {
  const _LocalVideo({
    required this.path,
    required this.name,
    required this.ext,
    required this.sizeBytes,
  });

  final String path;
  final String name;
  final String ext;
  final int sizeBytes;
}
