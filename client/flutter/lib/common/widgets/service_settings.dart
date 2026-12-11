import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/consts.dart';
import 'package:flutter_hbb/models/platform_model.dart';

/// Edit the fork-only update and wake-on-LAN service parameters.
///
/// Examples are placeholders only. No production server address is compiled
/// into the client or written unless the user explicitly enters it.
Future<void> showServiceSettings(BuildContext context) async {
  await showDialog<void>(
    context: context,
    builder: (_) => const _ServiceSettingsDialog(),
  );
}

class _ServiceSettingsDialog extends StatefulWidget {
  const _ServiceSettingsDialog();

  @override
  State<_ServiceSettingsDialog> createState() => _ServiceSettingsDialogState();
}

class _ServiceSettingsDialogState extends State<_ServiceSettingsDialog> {
  late final TextEditingController _checkUrl;
  late final TextEditingController _owner;
  late final TextEditingController _repo;
  late final TextEditingController _relayUrl;
  late final TextEditingController _relayToken;
  late bool _updateEnabled;
  late bool _wolEnabled;
  String? _error;

  String _option(String key) => bind.mainGetOptionSync(key: key);

  @override
  void initState() {
    super.initState();
    _checkUrl = TextEditingController(text: _option(kOptionUpdateCheckUrl));
    _owner = TextEditingController(
        text: _option(kOptionUpdateReleaseOwner));
    _repo = TextEditingController(text: _option(kOptionUpdateReleaseRepo));
    _relayUrl = TextEditingController(text: _option(kOptionWolRelayUrl));
    _relayToken = TextEditingController(text: _option(kOptionWolRelayToken));
    _updateEnabled =
        _option(kOptionEnableCheckUpdate) == 'Y' && _checkUrl.text.isNotEmpty;
    _wolEnabled = _option(kOptionAllowWol) == 'Y';
  }

  @override
  void dispose() {
    _checkUrl.dispose();
    _owner.dispose();
    _repo.dispose();
    _relayUrl.dispose();
    _relayToken.dispose();
    super.dispose();
  }

  bool _validUrl(String value) {
    if (value.isEmpty) return false;
    final uri = Uri.tryParse(value);
    return uri != null &&
        uri.scheme == 'https' &&
        uri.host.isNotEmpty &&
        uri.userInfo.isEmpty &&
        !uri.hasQuery &&
        !uri.hasFragment;
  }

  bool _validRepoPart(String value) =>
      RegExp(r'^[A-Za-z0-9._-]+$').hasMatch(value);

  Future<void> _save() async {
    final checkUrl = _checkUrl.text.trim();
    final owner = _owner.text.trim();
    final repo = _repo.text.trim();
    final relayUrl = _relayUrl.text.trim();
    final relayToken = _relayToken.text.trim();
    if (_updateEnabled) {
      if (!_validUrl(checkUrl) ||
          !_validRepoPart(owner) ||
          !_validRepoPart(repo)) {
        setState(() => _error = translate('Invalid update service settings'));
        return;
      }
    }
    if (relayUrl.isNotEmpty && !_validUrl(relayUrl)) {
      setState(() => _error = translate('Invalid WOL relay URL'));
      return;
    }
    if (relayUrl.isNotEmpty && relayToken.isEmpty) {
      setState(() => _error = translate('WOL relay token is required'));
      return;
    }
    await bind.mainSetOption(
        key: kOptionEnableCheckUpdate, value: _updateEnabled ? 'Y' : 'N');
    await bind.mainSetOption(key: kOptionUpdateCheckUrl, value: checkUrl);
    await bind.mainSetOption(key: kOptionUpdateReleaseOwner, value: owner);
    await bind.mainSetOption(key: kOptionUpdateReleaseRepo, value: repo);
    await bind.mainSetOption(
        key: kOptionAllowWol, value: _wolEnabled ? 'Y' : 'N');
    await bind.mainSetOption(key: kOptionWolRelayUrl, value: relayUrl);
    await bind.mainSetOption(key: kOptionWolRelayToken, value: relayToken);
    if (mounted) Navigator.of(context).pop();
  }

  void _fillExample() {
    setState(() {
      _checkUrl.text = 'https://updates.example.com/version/latest';
      _owner.text = 'example-org';
      _repo.text = 'example-rustdesk';
      _relayUrl.text = 'https://wol.example.com/api/internal/wol';
      _relayToken.text = '';
    });
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(translate('Service and update')),
      content: SizedBox(
        width: 520,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(translate('Auto update')),
                value: _updateEnabled,
                onChanged: (v) => setState(() => _updateEnabled = v),
              ),
              TextField(
                controller: _checkUrl,
                decoration: InputDecoration(
                  labelText: translate('Update check URL'),
                  hintText: 'https://updates.example.com/version/latest',
                ),
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _owner,
                      decoration: InputDecoration(
                        labelText: translate('Release owner'),
                        hintText: 'example-org',
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: TextField(
                      controller: _repo,
                      decoration: InputDecoration(
                        labelText: translate('Release repo'),
                        hintText: 'example-rustdesk',
                      ),
                    ),
                  ),
                ],
              ),
              const Divider(height: 28),
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(translate('Remote wake')),
                value: _wolEnabled,
                onChanged: (v) => setState(() => _wolEnabled = v),
              ),
              TextField(
                controller: _relayUrl,
                decoration: InputDecoration(
                  labelText: translate('WOL relay URL'),
                  hintText: 'https://wol.example.com/api/internal/wol',
                ),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: _relayToken,
                obscureText: true,
                decoration: InputDecoration(
                  labelText: translate('WOL relay token'),
                  hintText: translate('Optional; required for relay'),
                ),
              ),
              if (_error != null) ...[
                const SizedBox(height: 8),
                Text(_error!, style: const TextStyle(color: Colors.red)),
              ],
              const SizedBox(height: 8),
              Align(
                alignment: Alignment.centerLeft,
                child: TextButton(
                  onPressed: _fillExample,
                  child: Text(translate('Fill example')),
                ),
              ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(translate('Cancel')),
        ),
        FilledButton(
          onPressed: _save,
          child: Text(translate('OK')),
        ),
      ],
    );
  }
}
