# Moy 的 OpenLogi Windows 版

基线为 AprilNEA/OpenLogi master 的 51f444d。Moyf/master 的 6b64b20 是它的祖先。
feat/windows-startup 只含启动设置，moy 在其上集成个人功能，只在本地维护。

## 启动行为

沿用 app_settings.launch_at_login 和当前用户 Run 键中的 OpenLogiAgent。
登录命令给 agent 增加 --login，只有登录时才按设置决定是否打开主窗。
app_settings.start_in_tray 默认为 true。旧配置缺字段取默认值，显式 false 保留。
手动冷启动且托盘图标可用时，托盘模式在创建窗口前启动 agent 并退出。
再次打开程序或使用托盘菜单可打开主窗。隐藏托盘图标时回退到主窗。

| 开机自启动 | 在托盘启动 | 登录 | 手动冷启动 |
| --- | --- | --- | --- |
| 开 | 开 | 托盘 | 托盘 |
| 开 | 关 | 主窗 | 主窗 |
| 关 | 开 | 不启动 | 托盘 |
| 关 | 关 | 不启动 | 主窗 |

## 个人功能来源

Moyf/feat/shared-profiles 从 v0.9.0 的 a5b507e 分出。移植顺序如下。

- 9e5dd8a → 9e71967 共享应用配置的名称与绑定应用编辑，反向标签页滚动。
- 01ca024 → 42764bd 保护配置归属，保留保存失败的草稿。
- 5ad8cba → 08932ee 明确保存返回类型。
- 1f54ca0 → 362b78b 补齐别名测试的 schema 版本。

德语合并保留上游删除配置的文案和个人新增的编辑文案。更新时先独立验证启动分支，再在本地重放个人改动。
安装布局为 OpenLogi.exe、openlogi-agent.exe、openlogi-overlay.exe 和 bin/openlogi.exe。
请勿把个人分支推到上游。
