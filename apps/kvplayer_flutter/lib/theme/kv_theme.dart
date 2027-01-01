import 'package:flutter/material.dart';

class KvAccent {
  const KvAccent(this.name, this.hex, this.color);

  final String name;
  final String hex;
  final Color color;
}

const List<KvAccent> kKvAccents = [
  KvAccent('Cobalt', '#3b82f6', Color(0xFF3B82F6)),
  KvAccent('Violet', '#8b5cf6', Color(0xFF8B5CF6)),
  KvAccent('Emerald', '#10b981', Color(0xFF10B981)),
  KvAccent('Amber', '#f59e0b', Color(0xFFF59E0B)),
  KvAccent('Rose', '#f43f5e', Color(0xFFF43F5E)),
];

ThemeData buildKvTheme({required bool dark, required Color accent}) {
  final scheme = ColorScheme.fromSeed(
    seedColor: accent,
    brightness: dark ? Brightness.dark : Brightness.light,
  ).copyWith(primary: accent);

  final scaffold = dark ? const Color(0xFF090B10) : const Color(0xFFF3F5F9);
  final surface = dark ? const Color(0xFF10141D) : Colors.white;
  final border = dark ? const Color(0xFF232B3B) : const Color(0xFFD4DBE8);

  return ThemeData(
    useMaterial3: true,
    brightness: dark ? Brightness.dark : Brightness.light,
    colorScheme: scheme,
    scaffoldBackgroundColor: scaffold,
    cardTheme: CardThemeData(
      color: surface,
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(14),
        side: BorderSide(color: border),
      ),
    ),
    dividerColor: border,
    sliderTheme: SliderThemeData(
      activeTrackColor: accent,
      thumbColor: Colors.white,
      overlayColor: accent.withValues(alpha: 0.2),
      trackHeight: 4,
    ),
  );
}
