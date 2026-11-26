# Sentinel Local - firewall and local network inventory (read-only).
# No external scan, DNS reputation lookup, packet capture or payload collection.

param(
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)

. "$PSScriptRoot/Common.ps1"

$envelope = New-AuditEnvelope -Module "network" -Description "Firewall profiles, TCP/UDP endpoints and local interfaces"

Invoke-AuditStep -Envelope $envelope -Context "firewall-profiles" -Action {
    $profiles = @(
        Get-NetFirewallProfile -ErrorAction Stop |
            Select-Object Name, Enabled, DefaultInboundAction, DefaultOutboundAction, LogAllowed, LogBlocked, LogFileName, NotifyOnListen
    )
    $envelope.data.firewall_profiles = $profiles
}

Invoke-AuditStep -Envelope $envelope -Context "tcp-connections" -Action {
    $processCache = @{}
    $connections = @(Get-NetTCPConnection -ErrorAction Stop | Sort-Object State, LocalPort)
    $rows = @(
        foreach ($connection in $connections) {
            $pidValue = $connection.OwningProcess
            if (-not $processCache.ContainsKey($pidValue)) {
                $processCache[$pidValue] = Get-Process -Id $pidValue -ErrorAction SilentlyContinue
            }
            $process = $processCache[$pidValue]
            $path = $null
            if ($process) {
                try { $path = $process.Path } catch { $path = $null }
            }
            [ordered]@{
                local_address  = $connection.LocalAddress
                local_port     = $connection.LocalPort
                remote_address = $connection.RemoteAddress
                remote_port    = $connection.RemotePort
                state          = $connection.State.ToString()
                pid            = $pidValue
                process_name   = if ($process) { $process.ProcessName } else { $null }
                process_path   = $path
            }
        }
    )
    $envelope.data.tcp = [ordered]@{
        count          = $rows.Count
        listening      = @($rows | Where-Object { $_.state -eq "Listen" }).Count
        established    = @($rows | Where-Object { $_.state -eq "Established" }).Count
        unique_remote_addresses = @(
            $rows |
                Where-Object { $_.remote_address -and $_.remote_address -notin @("0.0.0.0", "::", "127.0.0.1", "::1") } |
                ForEach-Object { $_.remote_address } |
                Sort-Object -Unique
        ).Count
        connections    = $rows
    }
}

Invoke-AuditStep -Envelope $envelope -Context "udp-endpoints" -Action {
    $endpoints = @(Get-NetUDPEndpoint -ErrorAction Stop | Sort-Object LocalPort)
    $rows = @(
        foreach ($endpoint in $endpoints) {
            $process = Get-Process -Id $endpoint.OwningProcess -ErrorAction SilentlyContinue
            $path = $null
            if ($process) {
                try { $path = $process.Path } catch { $path = $null }
            }
            [ordered]@{
                local_address = $endpoint.LocalAddress
                local_port    = $endpoint.LocalPort
                pid           = $endpoint.OwningProcess
                process_name  = if ($process) { $process.ProcessName } else { $null }
                process_path  = $path
            }
        }
    )
    $envelope.data.udp = [ordered]@{
        count     = $rows.Count
        endpoints = $rows
    }
}

Invoke-AuditStep -Envelope $envelope -Context "interfaces" -Action {
    $adapters = @(
        Get-NetIPConfiguration -ErrorAction Stop |
            ForEach-Object {
                [ordered]@{
                    interface_alias = $_.InterfaceAlias
                    interface_description = $_.InterfaceDescription
                    status          = if ($_.NetAdapter) { $_.NetAdapter.Status.ToString() } else { $null }
                    ipv4            = @($_.IPv4Address | Select-Object -ExpandProperty IPAddress -ErrorAction SilentlyContinue)
                    ipv6            = @($_.IPv6Address | Select-Object -ExpandProperty IPAddress -ErrorAction SilentlyContinue)
                    dns_servers     = @($_.DNSServer | Where-Object { $_.AddressFamily -eq 2 } | Select-Object -ExpandProperty ServerAddresses -ErrorAction SilentlyContinue)
                }
            }
    )
    $envelope.data.interfaces = $adapters
}

Invoke-AuditStep -Envelope $envelope -Context "listening-port-summary" -Action {
    $tcp = @(Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue)
    $grouped = @(
        $tcp |
            Group-Object LocalPort |
            Sort-Object { [int]$_.Name } |
            ForEach-Object {
                $process = Get-Process -Id $_.Group[0].OwningProcess -ErrorAction SilentlyContinue
                [ordered]@{
                    port         = [int]$_.Name
                    bindings     = @($_.Group | Select-Object -ExpandProperty LocalAddress -Unique)
                    process_name = if ($process) { $process.ProcessName } else { $null }
                }
            }
    )
    $envelope.data.listening_ports = [ordered]@{ count = $grouped.Count; ports = $grouped }
}

$null = Write-AuditFile -Envelope $envelope -OutputDirectory $OutputDirectory -Name "03-network"
