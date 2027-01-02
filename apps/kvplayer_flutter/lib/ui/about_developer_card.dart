import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class KvLogo extends StatelessWidget {
  const KvLogo({super.key, this.size = 44, this.borderRadius = 12});

  final double size;
  final double borderRadius;

  @override
  Widget build(BuildContext context) {
    return ClipRRect(
      borderRadius: BorderRadius.circular(borderRadius),
      child: Image.asset(
        'assets/logo.png',
        width: size,
        height: size,
        fit: BoxFit.cover,
        errorBuilder: (_, __, ___) => Container(
          width: size,
          height: size,
          decoration: BoxDecoration(
            color: Theme.of(context).colorScheme.primary,
            borderRadius: BorderRadius.circular(borderRadius),
          ),
          alignment: Alignment.center,
          child: Text(
            'KV',
            style: TextStyle(
              color: Colors.white,
              fontWeight: FontWeight.w900,
              fontSize: size * 0.38,
            ),
          ),
        ),
      ),
    );
  }
}

class AboutDeveloperCard extends StatelessWidget {
  const AboutDeveloperCard({
    super.key,
    required this.version,
    required this.rustCoreActive,
  });

  final String version;
  final bool rustCoreActive;

  void _copyLink(BuildContext context, String label, String value) {
    Clipboard.setData(ClipboardData(text: value));
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('$label copied: $value'),
        duration: const Duration(seconds: 2),
        behavior: SnackBarBehavior.floating,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final cs = Theme.of(context).colorScheme;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                const KvLogo(size: 56, borderRadius: 16),
                const SizedBox(width: 16),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'KVPlayer $version',
                        style: const TextStyle(
                          fontSize: 20,
                          fontWeight: FontWeight.w800,
                        ),
                      ),
                      const SizedBox(height: 2),
                      Text(
                        rustCoreActive
                            ? 'Rust Core (kv-ffi) + Flutter'
                            : 'Flutter Cross-Platform Edition',
                        style: TextStyle(
                          color: cs.primary,
                          fontSize: 12,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                      const Text(
                        'Fast · Lightweight · Privacy-First · MIT License',
                        style: TextStyle(fontSize: 12, color: Colors.grey),
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const Padding(
              padding: EdgeInsets.symmetric(vertical: 14),
              child: Divider(height: 1),
            ),
            const Text(
              'DEVELOPER',
              style: TextStyle(
                fontSize: 11,
                fontWeight: FontWeight.w800,
                letterSpacing: 1.1,
                color: Colors.grey,
              ),
            ),
            const SizedBox(height: 8),
            const ListTile(
              contentPadding: EdgeInsets.zero,
              leading: CircleAvatar(
                child: Icon(Icons.person_rounded),
              ),
              title: Text(
                'Rahul Kuzur',
                style: TextStyle(fontWeight: FontWeight.w700),
              ),
              subtitle: Text('Creator & Lead Developer of KVPlayer'),
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                ActionChip(
                  avatar: const Icon(Icons.code_rounded, size: 16),
                  label: const Text('GitHub'),
                  onPressed: () => _copyLink(
                    context,
                    'GitHub',
                    'https://github.com/rahulkuzur3/KVPlayer',
                  ),
                ),
                ActionChip(
                  avatar: const Icon(Icons.public_rounded, size: 16),
                  label: const Text('Website'),
                  onPressed: () => _copyLink(
                    context,
                    'Website',
                    'https://kvplayer.kuzur.uk',
                  ),
                ),
                ActionChip(
                  avatar: const Icon(Icons.store_rounded, size: 16),
                  label: const Text('Microsoft Store'),
                  onPressed: () => _copyLink(
                    context,
                    'Microsoft Store',
                    'https://apps.microsoft.com/detail/9p2z4w2cc734',
                  ),
                ),
                ActionChip(
                  avatar: const Icon(Icons.inventory_2_rounded, size: 16),
                  label: const Text('Snapcraft'),
                  onPressed: () => _copyLink(
                    context,
                    'Snapcraft',
                    'https://snapcraft.io/kvplayer',
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

void showAboutDeveloperDialog(
  BuildContext context, {
  required String version,
  required bool rustCoreActive,
}) {
  showDialog<void>(
    context: context,
    builder: (ctx) => Dialog(
      backgroundColor: Colors.transparent,
      insetPadding: const EdgeInsets.all(20),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 460),
        child: SingleChildScrollView(
          child: AboutDeveloperCard(
            version: version,
            rustCoreActive: rustCoreActive,
          ),
        ),
      ),
    ),
  );
}
