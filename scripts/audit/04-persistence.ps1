# Sentinel Local - processes, services and persistence inventory (read-only).
# Command lines and service arguments are reduced to executable path + argument flag
# so tokens or passwords are not written to audit output.

param(
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)

. "$PSScriptRoot/Common.ps1"

$envelope = New-AuditEnvelope -Module "persistence" -Description "Process, service, startup, scheduled task, WMI and driver inventory"

Invoke-AuditStep -Envelope $envelope -Context "processes" -Action {
    $processes = @(Get-CimInstance -ClassName Win32_Process -ErrorAction Stop | Sort-Object ProcessId)
    $rows = @(
        foreach ($process in $processes) {
            [ordered]@{
                pid             = $process.ProcessId
                parent_pid      = $process.ParentProcessId
                name            = $process.Name
                executable_path = $process.ExecutablePath
                creation_time   = if ($process.CreationDate) { $process.CreationDate.ToUniversalTime().ToString("o") } else { $null }
                session_id      = $process.SessionId
            }
        }
    )
    $envelope.data.processes = [ordered]@{
        count = $rows.Count
        items = $rows
    }
}

Invoke-AuditStep -Envelope $envelope -Context "services" -Action {
    $services = @(Get-CimInstance -ClassName Win32_Service -ErrorAction Stop | Sort-Object Name)
    $rows = @(
        foreach ($service in $services) {
            $parsed = Get-ExecutableFromCommandLine -CommandLine $service.PathName
            [ordered]@{
                name             = $service.Name
                display_name     = $service.DisplayName
                state            = $service.State
                start_mode       = $service.StartMode
                start_name       = $service.StartName
                executable_path  = $parsed.executable
                path_has_arguments = $parsed.has_arguments
                process_id       = $service.ProcessId
                desktop_interact = $service.DesktopInteract
            }
        }
    )
    $envelope.data.services = [ordered]@{
        count = $rows.Count
        running = @($rows | Where-Object { $_.state -eq "Running" }).Count
        items = $rows
    }
}

Invoke-AuditStep -Envelope $envelope -Context "startup-entries" -Action {
    $entries = @()
    $startupCommands = @(Get-CimInstance -ClassName Win32_StartupCommand -ErrorAction SilentlyContinue)
    foreach ($entry in $startupCommands) {
        $parsed = Get-ExecutableFromCommandLine -CommandLine $entry.Command
        $entries += [ordered]@{
            name             = $entry.Name
            location         = $entry.Location
            source           = "Win32_StartupCommand"
            executable_path  = $parsed.executable
            path_has_arguments = $parsed.has_arguments
        }
    }

    $runKeys = @(
        "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run",
        "HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce",
        "HKLM:\Software\Microsoft\Windows\CurrentVersion\Run",
        "HKLM:\Software\Microsoft\Windows\CurrentVersion\RunOnce",
        "HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
        "HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\RunOnce"
    )
    foreach ($key in $runKeys) {
        $properties = Get-ItemProperty -Path $key -ErrorAction SilentlyContinue
        if (-not $properties) { continue }
        foreach ($property in $properties.PSObject.Properties) {
            if ($property.Name -like "PS*") { continue }
            $parsed = Get-ExecutableFromCommandLine -CommandLine ([string]$property.Value)
            $entries += [ordered]@{
                name             = $property.Name
                location         = $key
                source           = "Registry Run key"
                executable_path  = $parsed.executable
                path_has_arguments = $parsed.has_arguments
            }
        }
    }

    $startupFolders = @(
        [Environment]::GetFolderPath("Startup"),
        [Environment]::GetFolderPath("CommonStartup")
    )
    foreach ($folder in $startupFolders) {
        if ([string]::IsNullOrWhiteSpace($folder) -or -not (Test-Path -LiteralPath $folder)) { continue }
        foreach ($file in Get-ChildItem -LiteralPath $folder -File -ErrorAction SilentlyContinue) {
            $entries += [ordered]@{
                name             = $file.Name
                location         = $folder
                source           = "Startup folder"
                executable_path  = $file.FullName
                path_has_arguments = $false
                sha256           = Get-FileSha256Safe -Path $file.FullName
            }
        }
    }
    $envelope.data.startup = [ordered]@{ count = $entries.Count; items = $entries }
}

Invoke-AuditStep -Envelope $envelope -Context "scheduled-tasks" -Action {
    $allTasks = @(Get-ScheduledTask -ErrorAction Stop)
    $nonMicrosoft = @($allTasks | Where-Object { $_.TaskPath -notlike "\Microsoft\Windows\*" -and $_.TaskPath -notlike "\Microsoft\Office\*" })
    $rows = @(
        foreach ($task in $nonMicrosoft) {
            $info = $null
            try { $info = Get-ScheduledTaskInfo -TaskName $task.TaskName -TaskPath $task.TaskPath -ErrorAction Stop } catch { $info = $null }
            $actionRows = @(
                foreach ($action in @($task.Actions)) {
                    [ordered]@{
                        execute = $action.Execute
                        has_arguments = -not [string]::IsNullOrWhiteSpace($action.Arguments)
                        working_directory = $action.WorkingDirectory
                        type = $action.CimClass.CimClassName
                    }
                }
            )
            [ordered]@{
                task_path        = $task.TaskPath
                task_name        = $task.TaskName
                state            = $task.State.ToString()
                author           = $task.Author
                description      = $task.Description
                last_run_utc     = if ($info -and $info.LastRunTime) { $info.LastRunTime.ToUniversalTime().ToString("o") } else { $null }
                next_run_utc     = if ($info -and $info.NextRunTime) { $info.NextRunTime.ToUniversalTime().ToString("o") } else { $null }
                last_result      = if ($info) { $info.LastTaskResult } else { $null }
                principal_user   = if ($task.Principal) { $task.Principal.UserId } else { $null }
                run_level        = if ($task.Principal) { $task.Principal.RunLevel.ToString() } else { $null }
                actions          = $actionRows
                trigger_count    = @($task.Triggers).Count
            }
        }
    )
    $envelope.data.scheduled_tasks = [ordered]@{
        total_count         = $allTasks.Count
        non_microsoft_count = $nonMicrosoft.Count
        items               = $rows
    }
}

Invoke-AuditStep -Envelope $envelope -Context "wmi-subscriptions" -Action {
    $filters = @(Get-CimInstance -Namespace "root/subscription" -ClassName "__EventFilter" -ErrorAction Stop | Select-Object Name, EventNamespace, QueryLanguage)
    $commandConsumers = @(Get-CimInstance -Namespace "root/subscription" -ClassName "CommandLineEventConsumer" -ErrorAction SilentlyContinue | Select-Object Name)
    $scriptConsumers = @(Get-CimInstance -Namespace "root/subscription" -ClassName "ActiveScriptEventConsumer" -ErrorAction SilentlyContinue | Select-Object Name, ScriptingEngine)
    $bindings = @(Get-CimInstance -Namespace "root/subscription" -ClassName "__FilterToConsumerBinding" -ErrorAction SilentlyContinue | Select-Object Filter, Consumer)
    $envelope.data.wmi_subscriptions = [ordered]@{
        event_filter_count      = $filters.Count
        command_consumer_count  = $commandConsumers.Count
        script_consumer_count   = $scriptConsumers.Count
        binding_count           = $bindings.Count
        filters                 = $filters
        note                    = "Consumer commands and script bodies are intentionally not printed."
    }
}

Invoke-AuditStep -Envelope $envelope -Context "winlogon" -Action {
    $winlogon = Get-ItemProperty -Path "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon" -ErrorAction Stop
    $envelope.data.winlogon = [ordered]@{
        shell    = $winlogon.Shell
        userinit = $winlogon.Userinit
        taskman  = if ($winlogon.PSObject.Properties["Taskman"]) { $winlogon.Taskman } else { $null }
    }
}

Invoke-AuditStep -Envelope $envelope -Context "drivers" -Action {
    $drivers = @(Get-CimInstance -ClassName Win32_SystemDriver -ErrorAction Stop)
    $running = @($drivers | Where-Object { $_.State -eq "Running" })
    $unusualPaths = @(
        $running | Where-Object {
            $_.PathName -and ($_.PathName -notlike "*\System32\drivers\*")
        } | Select-Object Name, DisplayName, State, StartMode, PathName
    )
    $envelope.data.drivers = [ordered]@{
        total_count      = $drivers.Count
        running_count    = $running.Count
        non_standard_path_running = $unusualPaths
    }
}

$null = Write-AuditFile -Envelope $envelope -OutputDirectory $OutputDirectory -Name "04-persistence"
