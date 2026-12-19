# Managing a task in Ask alo

Open Ask alo with Super+A, submit a request, and keep the task window focused. Press F7 for task details. A shortcut you have bound yourself takes priority.

| Key | What happens |
| --- | --- |
| F5 | After completion, interruption or a confirmed stop, put the latest request in an empty reply box. Review it and press Enter to send. Existing drafts and queued replies are preserved. |
| F6 | Hold approval of changes and queue outgoing replies. Press again to resume. A pending card still needs a decision. A queued reply goes when the current turn ends and no card is waiting. |
| F7 | Show or hide the controls, approval decisions, automatic actions, their results and activity in this window. These extra rows stay out of the conversation sent to the model. Use Page Up and Page Down to read them. |
| F8 | Request Stop. If only a queued reply remains, withdraw it into the draft. A running task stays in Stopping until confirmation arrives. |

After Stop, the count includes approved and automatic actions the system reported as successful. F7 labels automatic actions separately from decisions you made. A missing report, a failed action or an unknown result can still mean something changed. Check the application before retrying.

F6 leaves running actions, automatic actions and model calls alone. You can still decline a card. Use Stop to request cancellation. Stopping cannot undo earlier changes.

## Reading the result

Planning means the agent has the request. The approval card shows the proposed action. Executing means an approval was sent and the machine has yet to reply. Following up means the agent has the result and still owns the turn. Complete means the conversation turn ended. Check the actual outcome in the conversation before retrying. An interrupted request can have changed files before it stopped.

## Try it with a disposable file

1. Set approvals to **Ask me each time**. Request a file rename in a test folder and wait for the card.
2. Press F6, select Allow once and press Enter. Verify that the card stays open and the file keeps its old name.
3. Press F6 again. Verify that the file is unchanged until you explicitly approve. Check the new name and the approval record in F7.
4. After the answer, press F5. Verify the draft appears and nothing runs. Edit it to request a different operation or clear it with Escape.
5. In another request, queue a reply while paused. After alo finishes, press F8 and check that the reply returns to the draft without being sent.
