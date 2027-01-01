import 'package:flutter/material.dart';
import 'package:media_kit_video/media_kit_video.dart';

import '../main.dart';
import '../theme/kv_theme.dart';

class DesktopShell extends StatelessWidget {
  const DesktopShell({super.key, required this.controller});

  final KvPlayerController controller;

  @override
  Widget build(BuildContext context) {
    final cs = Theme.of(context).colorScheme;
    final dark = controller.darkMode;
    final surface = dark ? const Color(0xFF10141D) : Colors.white;
    final border = dark ? const Color(0xFF232B3B) : const Color(0xFFD4DBE8);

    return Scaffold(
      body: Row(
        children: [
          // Slim Desktop Navigation Rail
          Container(
            width: 82,
            decoration: BoxDecoration(
              color: surface,
              border: Border(right: BorderSide(color: border)),
            ),
            child: Column(
              children: [
                const SizedBox(height: 18),
                Container(
                  width: 44,
                  height: 44,
                  decoration: BoxDecoration(
                    color: cs.primary,
                    borderRadius: BorderRadius.circular(12),
                  ),
                  alignment: Alignment.center,
                  child: const Text(
                    'KV',
                    style: TextStyle(
                      color: Colors.white,
                      fontWeight: FontWeight.w800,
                      fontSize: 16,
                    ),
                  ),
                ),
                const SizedBox(height: 24),
                _RailItem(
                  icon: Icons.play_circle_fill_rounded,
                  label: 'Player',
                  active: controller.activeTab == 0,
                  onTap: () => controller.setTab(0),
                ),
                _RailItem(
                  icon: Icons.video_library_rounded,
                  label: 'Library',
                  active: controller.activeTab == 1,
                  onTap: () => controller.setTab(1),
                ),
                _RailItem(
                  icon: Icons.queue_music_rounded,
                  label: 'Queue',
                  active: controller.activeTab == 2,
                  onTap: () => controller.setTab(2),
                ),
                _RailItem(
                  icon: Icons.settings_rounded,
                  label: 'Settings',
                  active: controller.activeTab == 3,
                  onTap: () => controller.setTab(3),
                ),
                const Spacer(),
                IconButton(
                  tooltip: dark ? 'Light Theme' : 'Dark Theme',
                  icon: Icon(dark ? Icons.light_mode_rounded : Icons.dark_mode_rounded),
                  onPressed: controller.toggleTheme,
                ),
                const SizedBox(height: 14),
              ],
            ),
          ),

          // Right Workspace
          Expanded(
            child: Column(
              children: [
                // Top Studio Header Bar
                Container(
                  height: 50,
                  padding: const EdgeInsets.symmetric(horizontal: 18),
                  decoration: BoxDecoration(
                    color: surface,
                    border: Border(bottom: BorderSide(color: border)),
                  ),
                  child: Row(
                    children: [
                      Expanded(
                        child: Text(
                          controller.hasMedia
                              ? controller.nowPlayingTitle
                              : 'KVPlayer 3.0.2 Studio · Rust Core + Flutter',
                          overflow: TextOverflow.ellipsis,
                          style: const TextStyle(
                            fontWeight: FontWeight.w700,
                            fontSize: 14,
                          ),
                        ),
                      ),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                        decoration: BoxDecoration(
                          color: cs.primary.withValues(alpha: 0.14),
                          borderRadius: BorderRadius.circular(999),
                        ),
                        child: Text(
                          controller.rustCoreActive
                              ? 'Rust Core v${controller.coreVersion}'
                              : 'Flutter Shell',
                          style: TextStyle(
                            color: cs.primary,
                            fontSize: 11,
                            fontWeight: FontWeight.w700,
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      FilledButton.tonalIcon(
                        onPressed: controller.openFile,
                        icon: const Icon(Icons.folder_open_rounded, size: 17),
                        label: const Text('Open Media'),
                      ),
                    ],
                  ),
                ),

                if (controller.statusMessage.isNotEmpty)
                  Material(
                    color: cs.primary.withValues(alpha: 0.14),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
                      child: Row(
                        children: [
                          Expanded(
                            child: Text(
                              controller.statusMessage,
                              style: const TextStyle(fontSize: 12),
                            ),
                          ),
                          IconButton(
                            visualDensity: VisualDensity.compact,
                            icon: const Icon(Icons.close, size: 16),
                            onPressed: controller.dismissStatus,
                          ),
                        ],
                      ),
                    ),
                  ),

                // Main Content Area
                Expanded(
                  child: switch (controller.activeTab) {
                    0 => _buildStage(context, surface, border),
                    1 => _buildLibrary(context),
                    2 => _buildQueue(context),
                    _ => _buildSettings(context),
                  },
                ),

                // Bottom Desktop Transport Deck
                Container(
                  height: 92,
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
                  decoration: BoxDecoration(
                    color: surface,
                    border: Border(top: BorderSide(color: border)),
                  ),
                  child: Column(
                    children: [
                      SizedBox(
                        height: 22,
                        child: Slider(
                          value: controller.progress,
                          onChanged: controller.seekNormalized,
                        ),
                      ),
                      Expanded(
                        child: Row(
                          children: [
                            SizedBox(
                              width: 190,
                              child: Row(
                                children: [
                                  Text(
                                    controller.timeDisplay,
                                    style: const TextStyle(
                                      fontSize: 12,
                                      fontWeight: FontWeight.w600,
                                    ),
                                  ),
                                  const SizedBox(width: 8),
                                  TextButton(
                                    onPressed: controller.cycleSpeed,
                                    child: Text('${controller.speed}×'),
                                  ),
                                ],
                              ),
                            ),
                            Expanded(
                              child: Row(
                                mainAxisAlignment: MainAxisAlignment.center,
                                children: [
                                  IconButton(
                                    icon: const Icon(Icons.skip_previous_rounded),
                                    onPressed: controller.prev,
                                  ),
                                  IconButton(
                                    icon: const Icon(Icons.replay_10_rounded),
                                    onPressed: () => controller.seekRelative(-10),
                                  ),
                                  const SizedBox(width: 4),
                                  FilledButton(
                                    style: FilledButton.styleFrom(
                                      shape: const CircleBorder(),
                                      padding: const EdgeInsets.all(14),
                                    ),
                                    onPressed: controller.togglePlayPause,
                                    child: Icon(
                                      controller.isPlaying
                                          ? Icons.pause_rounded
                                          : Icons.play_arrow_rounded,
                                      size: 26,
                                    ),
                                  ),
                                  const SizedBox(width: 4),
                                  IconButton(
                                    icon: const Icon(Icons.forward_10_rounded),
                                    onPressed: () => controller.seekRelative(10),
                                  ),
                                  IconButton(
                                    icon: const Icon(Icons.skip_next_rounded),
                                    onPressed: controller.next,
                                  ),
                                ],
                              ),
                            ),
                            SizedBox(
                              width: 280,
                              child: Row(
                                mainAxisAlignment: MainAxisAlignment.end,
                                children: [
                                  IconButton(
                                    tooltip: 'Load Subtitle',
                                    icon: const Icon(Icons.closed_caption_rounded),
                                    onPressed: controller.openSubtitle,
                                  ),
                                  IconButton(
                                    tooltip: 'Media Info',
                                    icon: Icon(
                                      Icons.info_outline_rounded,
                                      color: controller.showInfoPanel ? cs.primary : null,
                                    ),
                                    onPressed: controller.toggleInfoPanel,
                                  ),
                                  IconButton(
                                    tooltip: 'Up Next Queue',
                                    icon: Icon(
                                      Icons.queue_music_rounded,
                                      color: controller.showQueueDrawer ? cs.primary : null,
                                    ),
                                    onPressed: controller.toggleQueueDrawer,
                                  ),
                                  IconButton(
                                    icon: Icon(
                                      controller.isMuted
                                          ? Icons.volume_off_rounded
                                          : Icons.volume_up_rounded,
                                    ),
                                    onPressed: controller.toggleMute,
                                  ),
                                  SizedBox(
                                    width: 78,
                                    child: Slider(
                                      value: controller.isMuted ? 0 : controller.volume,
                                      onChanged: controller.setVolume,
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildStage(BuildContext context, Color surface, Color border) {
    final cs = Theme.of(context).colorScheme;
    return Row(
      children: [
        Expanded(
          child: Container(
            color: const Color(0xFF05070A),
            child: Stack(
              fit: StackFit.expand,
              children: [
                if (controller.hasMedia)
                  Video(controller: controller.videoController, controls: NoVideoControls)
                else
                  Center(
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Container(
                          width: 84,
                          height: 84,
                          decoration: BoxDecoration(
                            color: cs.primary,
                            borderRadius: BorderRadius.circular(22),
                          ),
                          alignment: Alignment.center,
                          child: const Text(
                            'KV',
                            style: TextStyle(
                              color: Colors.white,
                              fontSize: 32,
                              fontWeight: FontWeight.w900,
                            ),
                          ),
                        ),
                        const SizedBox(height: 18),
                        const Text(
                          'KVPlayer 3.0.2 Studio',
                          style: TextStyle(
                            color: Colors.white,
                            fontSize: 30,
                            fontWeight: FontWeight.w800,
                          ),
                        ),
                        const SizedBox(height: 8),
                        const Text(
                          'Rust Core + Flutter · Hardware-accelerated playback · Zero telemetry',
                          style: TextStyle(color: Color(0xFF94A3B8), fontSize: 13),
                        ),
                        const SizedBox(height: 24),
                        Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            FilledButton.icon(
                              onPressed: controller.openFile,
                              icon: const Icon(Icons.play_arrow_rounded),
                              label: const Text('Open Media'),
                            ),
                            const SizedBox(width: 12),
                            OutlinedButton.icon(
                              onPressed: () {
                                controller.setTab(1);
                                controller.scanFolder();
                              },
                              icon: const Icon(Icons.folder_rounded),
                              label: const Text('Scan Folder'),
                            ),
                          ],
                        ),
                      ],
                    ),
                  ),
                if (controller.activeSubtitle.isNotEmpty)
                  Positioned(
                    bottom: 24,
                    left: 40,
                    right: 40,
                    child: Center(
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                        decoration: BoxDecoration(
                          color: Colors.black.withValues(alpha: 0.78),
                          borderRadius: BorderRadius.circular(10),
                        ),
                        child: Text(
                          controller.activeSubtitle,
                          textAlign: TextAlign.center,
                          style: const TextStyle(
                            color: Colors.white,
                            fontSize: 18,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    ),
                  ),
                if (controller.showInfoPanel)
                  Positioned(
                    top: 16,
                    left: 16,
                    child: Container(
                      width: 300,
                      padding: const EdgeInsets.all(14),
                      decoration: BoxDecoration(
                        color: const Color(0xEE0D121D),
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(color: const Color(0xFF334155)),
                      ),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'MEDIA INFO',
                            style: TextStyle(
                              color: cs.primary,
                              fontSize: 11,
                              fontWeight: FontWeight.w800,
                            ),
                          ),
                          const SizedBox(height: 8),
                          Text(
                            'Source: ${controller.currentSource ?? "None"}\n'
                            'Core: Rust kv-ffi v${controller.coreVersion}\n'
                            'Duration: ${controller.timeDisplay}\n'
                            'Speed: ${controller.speed}×\n'
                            'Subtitles: ${controller.subtitles.length} cues',
                            style: const TextStyle(color: Colors.white70, fontSize: 12),
                          ),
                        ],
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ),
        if (controller.showQueueDrawer)
          Container(
            width: 280,
            decoration: BoxDecoration(
              color: surface,
              border: Border(left: BorderSide(color: border)),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Padding(
                  padding: const EdgeInsets.all(14),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      const Text('Up Next', style: TextStyle(fontWeight: FontWeight.w700)),
                      Text('${controller.queue.length} items',
                          style: const TextStyle(fontSize: 12, color: Colors.grey)),
                    ],
                  ),
                ),
                const Divider(height: 1),
                Expanded(
                  child: ListView.builder(
                    itemCount: controller.queue.length,
                    itemBuilder: (_, i) {
                      final item = controller.queue[i];
                      final active = i == controller.currentIndex;
                      return ListTile(
                        dense: true,
                        selected: active,
                        title: Text(item.title, overflow: TextOverflow.ellipsis),
                        subtitle: Text(item.kind),
                        onTap: () => controller.playQueueIndex(i),
                      );
                    },
                  ),
                ),
              ],
            ),
          ),
      ],
    );
  }

  Widget _buildLibrary(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              const Expanded(
                child: Text(
                  'Media Library',
                  style: TextStyle(fontSize: 24, fontWeight: FontWeight.w800),
                ),
              ),
              FilledButton.icon(
                onPressed: controller.scanFolder,
                icon: const Icon(Icons.add_rounded),
                label: const Text('Add Folder'),
              ),
            ],
          ),
          const SizedBox(height: 14),
          Expanded(
            child: controller.library.isEmpty
                ? const Center(
                    child: Text('Scan a local folder to index videos and music offline.'),
                  )
                : ListView.separated(
                    itemCount: controller.library.length,
                    separatorBuilder: (_, __) => const SizedBox(height: 8),
                    itemBuilder: (_, i) {
                      final item = controller.library[i];
                      return Card(
                        child: ListTile(
                          leading: const Icon(Icons.play_arrow_rounded),
                          title: Text(item.title, overflow: TextOverflow.ellipsis),
                          subtitle: Text(item.source, overflow: TextOverflow.ellipsis),
                          onTap: () => controller.playLibraryIndex(i),
                        ),
                      );
                    },
                  ),
          ),
        ],
      ),
    );
  }

  Widget _buildQueue(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Text(
            'Playlists & Queue',
            style: TextStyle(fontSize: 24, fontWeight: FontWeight.w800),
          ),
          const SizedBox(height: 14),
          Expanded(
            child: controller.queue.isEmpty
                ? const Center(child: Text('Your queue is empty. Open a file to start playing.'))
                : ListView.separated(
                    itemCount: controller.queue.length,
                    separatorBuilder: (_, __) => const SizedBox(height: 8),
                    itemBuilder: (_, i) {
                      final item = controller.queue[i];
                      final active = i == controller.currentIndex;
                      return Card(
                        child: ListTile(
                          selected: active,
                          leading: Icon(active ? Icons.equalizer_rounded : Icons.movie_rounded),
                          title: Text(item.title, overflow: TextOverflow.ellipsis),
                          subtitle: Text(item.kind),
                          onTap: () => controller.playQueueIndex(i),
                        ),
                      );
                    },
                  ),
          ),
        ],
      ),
    );
  }

  Widget _buildSettings(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        const Text('Settings', style: TextStyle(fontSize: 24, fontWeight: FontWeight.w800)),
        const SizedBox(height: 16),
        Card(
          child: SwitchListTile(
            title: const Text('Dark Mode', style: TextStyle(fontWeight: FontWeight.w600)),
            subtitle: const Text('Persisted via Rust kv-settings crate'),
            value: controller.darkMode,
            onChanged: (_) => controller.toggleTheme(),
          ),
        ),
        const SizedBox(height: 12),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Row(
              children: [
                const Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text('Accent Color', style: TextStyle(fontWeight: FontWeight.w600)),
                      SizedBox(height: 2),
                      Text('Customize your KVPlayer Studio identity',
                          style: TextStyle(fontSize: 12, color: Colors.grey)),
                    ],
                  ),
                ),
                Wrap(
                  spacing: 10,
                  children: [
                    for (int i = 0; i < kKvAccents.length; i++)
                      GestureDetector(
                        onTap: () => controller.setAccent(i),
                        child: Container(
                          width: 28,
                          height: 28,
                          decoration: BoxDecoration(
                            color: kKvAccents[i].color,
                            shape: BoxShape.circle,
                            border: controller.accentIndex == i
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
        const SizedBox(height: 12),
        Card(
          child: ListTile(
            leading: const Icon(Icons.shield_rounded),
            title: const Text('Privacy & Open Source', style: TextStyle(fontWeight: FontWeight.w600)),
            subtitle: const Text('No accounts · No ads · No telemetry · MIT License'),
            trailing: Text(
              'v${controller.coreVersion}',
              style: TextStyle(
                color: Theme.of(context).colorScheme.primary,
                fontWeight: FontWeight.w700,
              ),
            ),
          ),
        ),
      ],
    );
  }
}

class _RailItem extends StatelessWidget {
  const _RailItem({
    required this.icon,
    required this.label,
    required this.active,
    required this.onTap,
  });

  final IconData icon;
  final String label;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final cs = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: InkWell(
        borderRadius: BorderRadius.circular(12),
        onTap: onTap,
        child: Container(
          width: 64,
          padding: const EdgeInsets.symmetric(vertical: 10),
          decoration: BoxDecoration(
            color: active ? cs.primary.withValues(alpha: 0.16) : Colors.transparent,
            borderRadius: BorderRadius.circular(12),
          ),
          child: Column(
            children: [
              Icon(icon, color: active ? cs.primary : Colors.grey),
              const SizedBox(height: 3),
              Text(
                label,
                style: TextStyle(
                  fontSize: 10,
                  fontWeight: active ? FontWeight.w700 : FontWeight.w500,
                  color: active ? cs.primary : Colors.grey,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
