import 'package:flutter/material.dart';
import 'package:media_kit_video/media_kit_video.dart';

import '../main.dart';
import '../theme/kv_theme.dart';

class MobileShell extends StatefulWidget {
  const MobileShell({super.key, required this.controller});

  final KvPlayerController controller;

  @override
  State<MobileShell> createState() => _MobileShellState();
}

class _MobileShellState extends State<MobileShell> {
  bool _showHud = true;

  KvPlayerController get c => widget.controller;

  @override
  Widget build(BuildContext context) {
    final cs = Theme.of(context).colorScheme;
    return Scaffold(
      body: SafeArea(
        child: Column(
          children: [
            if (c.statusMessage.isNotEmpty)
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
                        icon: const Icon(Icons.close, size: 18),
                        onPressed: c.dismissStatus,
                      ),
                    ],
                  ),
                ),
              ),
            Expanded(
              child: switch (c.activeTab) {
                0 => _buildPlayer(context),
                1 => _buildLibrary(context),
                2 => _buildQueue(context),
                _ => _buildSettings(context),
              },
            ),
          ],
        ),
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: c.activeTab,
        onDestinationSelected: c.setTab,
        destinations: const [
          NavigationDestination(icon: Icon(Icons.play_arrow_rounded), label: 'Play'),
          NavigationDestination(icon: Icon(Icons.video_library_rounded), label: 'Library'),
          NavigationDestination(icon: Icon(Icons.queue_music_rounded), label: 'Queue'),
          NavigationDestination(icon: Icon(Icons.settings_rounded), label: 'Settings'),
        ],
      ),
    );
  }

  Widget _buildPlayer(BuildContext context) {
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
                  Container(
                    width: 82,
                    height: 82,
                    decoration: BoxDecoration(
                      color: cs.primary,
                      borderRadius: BorderRadius.circular(24),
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
                    'KVPlayer 3.0.2',
                    style: TextStyle(
                      color: Colors.white,
                      fontSize: 30,
                      fontWeight: FontWeight.w800,
                    ),
                  ),
                  const SizedBox(height: 8),
                  const Text(
                    'Rust Core + Flutter · Built for touch.',
                    textAlign: TextAlign.center,
                    style: TextStyle(color: Color(0xFF94A3B8), fontSize: 14),
                  ),
                  const SizedBox(height: 28),
                  SizedBox(
                    width: double.infinity,
                    height: 50,
                    child: FilledButton.icon(
                      onPressed: c.openFile,
                      icon: const Icon(Icons.play_arrow_rounded),
                      label: const Text('Open Media', style: TextStyle(fontSize: 15)),
                    ),
                  ),
                  const SizedBox(height: 12),
                  SizedBox(
                    width: double.infinity,
                    height: 50,
                    child: OutlinedButton.icon(
                      onPressed: () {
                        c.setTab(1);
                        c.scanFolder();
                      },
                      icon: const Icon(Icons.folder_rounded),
                      label: const Text('Scan Library', style: TextStyle(fontSize: 15)),
                    ),
                  ),
                ],
              ),
            ),

          if (c.hasMedia && _showHud)
            Positioned(
              top: 0,
              left: 0,
              right: 0,
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
                color: Colors.black.withValues(alpha: 0.65),
                child: Row(
                  children: [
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
                      icon: const Icon(Icons.closed_caption_rounded, color: Colors.white),
                      onPressed: c.openSubtitle,
                    ),
                    IconButton(
                      icon: const Icon(Icons.speed_rounded, color: Colors.white),
                      onPressed: c.cycleSpeed,
                    ),
                  ],
                ),
              ),
            ),

          if (c.activeSubtitle.isNotEmpty)
            Positioned(
              left: 16,
              right: 16,
              bottom: _showHud ? 156 : 24,
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.78),
                  borderRadius: BorderRadius.circular(8),
                ),
                child: Text(
                  c.activeSubtitle,
                  textAlign: TextAlign.center,
                  style: const TextStyle(
                    color: Colors.white,
                    fontSize: 15,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
            ),

          if (c.hasMedia && _showHud)
            Positioned(
              bottom: 0,
              left: 0,
              right: 0,
              child: Container(
                padding: const EdgeInsets.fromLTRB(16, 10, 16, 14),
                color: Colors.black.withValues(alpha: 0.78),
                child: Column(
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
        ],
      ),
    );
  }

  Widget _buildLibrary(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Row(
          children: [
            const Expanded(
              child: Text('Library', style: TextStyle(fontSize: 24, fontWeight: FontWeight.w800)),
            ),
            FilledButton.icon(
              onPressed: c.scanFolder,
              icon: const Icon(Icons.add_rounded),
              label: const Text('Scan'),
            ),
          ],
        ),
        const SizedBox(height: 12),
        if (c.library.isEmpty)
          const Padding(
            padding: EdgeInsets.only(top: 40),
            child: Center(child: Text('Tap Scan to index local videos & audio.')),
          ),
        for (int i = 0; i < c.library.length; i++)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Card(
              child: ListTile(
                contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
                leading: const Icon(Icons.play_circle_fill_rounded, size: 32),
                title: Text(c.library[i].title, overflow: TextOverflow.ellipsis),
                subtitle: Text(c.library[i].source, overflow: TextOverflow.ellipsis),
                onTap: () => c.playLibraryIndex(i),
              ),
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
                    ? Icons.equalizer_rounded
                    : Icons.movie_rounded),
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
        Card(
          child: ListTile(
            leading: const Icon(Icons.shield_rounded),
            title: const Text('KVPlayer 3.0.2 · Privacy First'),
            subtitle: Text('Rust Core v${c.coreVersion} · No ads · No telemetry · MIT'),
          ),
        ),
      ],
    );
  }
}
