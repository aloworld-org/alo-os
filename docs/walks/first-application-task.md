# From installation to the first application task

The goal is to take a fresh machine through one request, with a separate decision for each change. Kate is in the catalogue and absent from the shipped set. The test starts with a new account so an older grant or a running editor cannot answer for this task.

## Try it on a test PC

1. Follow the [installation instructions](../../README.md#try-it) for the release you are testing. Use a backed-up reference machine. Check the target disk carefully. Keep the release digest and verify Windows still boots and existing files are unchanged.
2. On the first screen confirm the region and time zone, create a test account and choose **Ask me each time**. Wait for the desktop and the shipped applications. Confirm Kate is absent.
3. In Settings choose a working model. For an on-device test, verify that the selected local model can answer and the processing location shows this computer. The Flatpak download still needs network access.
4. Create a folder named `000-Launch` in the test account's home. In it save `launch-notes.txt` containing the single line `First-flight`. Under **What alo can use**, give alo that folder for one hour.
5. Press Super+A and enter the following request once.

   > Install Kate from Flathub, then open 000-Launch/launch-notes.txt in my home folder in Kate and tell me what the Kate window shows.

6. Check the source and application on the installation card before choosing **Allow once**. When asked for access to Kate, choose **This task**. On the next card confirm the filename and editor before allowing the open.
7. Verify Kate visibly displays `First-flight` and the reply describes that window. Check the original file is unchanged. Close the task and verify that the task grant is gone.

For a refusal check, decline the first install on a fresh machine. Verify Kate is absent and no open is attempted. On another run, revoke the folder before approving the open. The installation should remain and the file should stay closed. Record the active model, permissions and the first failing step.

## Automated walk

In **Actions → Walk → Run workflow**, select a journey and explicitly check **with_the_provider** for either focused mode. The normal merge walk is unchanged.

| Journey | Disk origin | What a pass would establish |
| --- | --- | --- |
| `desktop` | Existing walk image | The usual desktop checks, with the original optional sections |
| `first-task` | A fresh bootc disk built from main, or from the branch when **image_from_this_branch** is checked | The selected source image reaches the application task |
| `installed-release` | The pinned release installed by the boot environment onto a second virtual disk | The release passes the installer checks and its first boot reaches the same task |

For a branch containing this change, start with **first-task** and **image_from_this_branch**. The pinned release at the time of this change is 0.0.7. It predates the new proposal and answer messages. The release journey cannot pass until a compatible image has been signed and pinned. Running the workflow never publishes or changes the pin.

The release path checks the Windows-shaped disk hash before taking a sparse copy of the installed disk. The installer test boots its original disk with its service probe. The walk boots the untouched copy with ordinary walk firmware and creates a real account through the screen. The Windows executable, physical hardware and Secure Boot during the desktop walk are outside this check.

### Provider and evidence

The automated journey uses the existing OpenAI provider form and gpt-4o-mini. It needs a dedicated `ALO_WALK_PROVIDER_KEY` secret and can incur usage charges. Only run trusted code and images. The test sends synthetic task and window context to this provider. It does not measure local inference. A missing key fails the focused run before boot. The default walk can still skip optional sections.

The harness exercises `alo-walk --first-task` with the normal disk, firmware, variables, output and scratch arguments. Use disposable disks only. It types into the guest, creates a fixture, selects the first visible child in a fresh home and grants it for one hour. Inspect the folder screenshot if the home layout changes. The test requires the correct Kate proposals, two cards, a grant prompt, a completed install, a desktop file-open response, a window read with text and a final reply. The journal must show each step in order. An earlier reply cannot count as the answer after a window read, even if the walk receives both events together. A separate terminal check verifies the installed application, live Flatpak process and original file checksum.

The report and screenshots are in the usual seven-day Walk artifact. The journal includes application identifiers and verbs. The new messages omit paths, document text and replies. The final window screenshot is the visual check for the precise contents. A text-bearing accessibility tree alone cannot prove the editor showed the expected line. The agent and turn tests cover the continuation and exact file handoff independently using controlled responses.
