# 文件重命名工具使用说明

## 简介
这是一个用 Rust 编写的命令行工具，用于批量重命名文件夹内的文件。它支持多种重命名规则，并提供预览模式和递归处理功能。

## 安全性说明
**重要**：为了防止意外重命名系统文件或其他重要文件，此工具采用了多重安全措施：
1. 必须明确指定要处理的目录，不指定目录将导致工具报错并退出。
2. 默认运行在预览模式下，只显示将要进行的更改而不实际执行。
3. 在执行实际重命名操作前，工具会要求用户确认。

## 安装
确保您已安装 Rust 和 Cargo。然后克隆项目并构建：
```bash
git clone <repository-url>
cd file-renamer
cargo build --release
```

构建后的可执行文件位于 `target/release/file-renamer`。

## 使用方法
```bash
file-renamer -d <directory> -r <rule> [OPTIONS]
```

### 必需参数
- `-d, --directory <directory>`: 要处理的目录路径（必须指定）
- `-r, --rule <rule>`: 重命名规则（必须指定）

### 可选参数
- `-R, --recursive`: 递归处理子目录
- `-p, --preview`: 预览模式

### 支持的重命名规则
1. **添加前缀**: `prefix=<前缀>`
   - 示例: `prefix=NEW_`

2. **添加后缀**: `suffix=<后缀>`
   - 示例: `suffix=_backup`

3. **替换字符串**: `replace=<旧字符串>-><新字符串>`
   - 示例: `replace=old->new`

4. **序列号重命名**: `sequence=<前缀>`
   - 示例: `sequence=IMG_`

5. **转换为大写**: `toupper`
   - 示例: `toupper`

6. **转换为小写**: `tolower`
   - 示例: `tolower`

7. **移除空格**: `remove-spaces=<替换字符>`
   - 示例: `remove-spaces=_`

## 使用示例
```bash
# 1. 预览将要进行的更改（默认模式）
file-renamer -d /path/to/directory -r "prefix=NEW_"

# 2. 执行实际重命名操作（会要求用户确认）
file-renamer -d /path/to/directory -r "prefix=NEW_"

# 3. 将指定目录下所有文件的"old"替换为"new"（预览模式）
file-renamer -d /path/to/directory -r "replace=old->new" -p

# 4. 为指定目录及其子目录下的所有文件添加后缀"_backup"并执行重命名
file-renamer -d /path/to/directory -r "suffix=_backup" -R

# 5. 使用序列号重命名文件（预览模式）
file-renamer -d /path/to/directory -r "sequence=IMG_" -p

# 6. 转换文件名为大写（预览模式）
file-renamer -d /path/to/directory -r "toupper" -p
```

## 安全操作流程
1. 首先在预览模式下运行工具，检查将要进行的更改是否符合预期：
   ```bash
   file-renamer -d /path/to/directory -r "prefix=NEW_" -R -p
   ```

2. 确认预览结果无误后，不使用 `-p` 参数运行工具，它会要求您确认执行实际重命名：
   ```bash
   file-renamer -d /path/to/directory -r "prefix=NEW_" -R
   ```

## 注意事项
- **必须指定目录**：为了安全起见，工具要求必须使用 `-d/--directory` 参数指定要处理的目录。
- **用户确认**：在执行实际重命名操作前，工具会要求用户确认。
- 请谨慎使用递归模式 (-R)，确保它不会影响到不希望被重命名的文件。
- 在执行重命名操作前，强烈建议先使用预览模式查看将要进行的更改。
- 工具会检查目标文件名是否已存在，以避免覆盖现有文件。