#[derive(Debug, Clone)]
pub struct Process {
    pub id: u32,
    pub arrival_time: u32,
    pub burst_time: u32,
    pub completion_time: u32,
    pub turnaround_time: u32,
    pub waiting_time: u32,
}

impl Process {
    pub fn new(id: u32, arrival_time: u32, burst_time: u32) -> Self {
        Process {
            id,
            arrival_time,
            burst_time,
            completion_time: 0,
            turnaround_time: 0,
            waiting_time: 0,
        }
    }
}

/// Simulates the Shortest Job First (Non-Preemptive) algorithm
pub fn calculate_sjf(mut processes: Vec<Process>) -> Vec<Process> {
    let n = processes.len();
    let mut completed = 0;
    let mut current_time = 0;
    let mut is_completed = vec![false; n];
    let mut result = Vec::with_capacity(n);

    // Initial sort by arrival time to handle ties accurately
    processes.sort_by(|a, b| a.arrival_time.cmp(&b.arrival_time));

    while completed < n {
        let mut shortest_idx: Option<usize> = None;
        let mut min_burst = u32::MAX;

        // Find the process with the minimum burst time that has already arrived
        for i in 0..n {
            if !is_completed[i] && processes[i].arrival_time <= current_time {
                if processes[i].burst_time < min_burst {
                    min_burst = processes[i].burst_time;
                    shortest_idx = Some(i);
                } else if processes[i].burst_time == min_burst {
                    // Tie-breaker: If burst times are equal, pick the one that arrived first
                    if let Some(idx) = shortest_idx {
                        if processes[i].arrival_time < processes[idx].arrival_time {
                            shortest_idx = Some(i);
                        }
                    }
                }
            }
        }

        match shortest_idx {
            Some(idx) => {
                // Execute the selected process
                let p = &mut processes[idx];
                
                current_time += p.burst_time;
                p.completion_time = current_time;
                p.turnaround_time = p.completion_time - p.arrival_time;
                p.waiting_time = p.turnaround_time - p.burst_time;

                is_completed[idx] = true;
                completed += 1;
                
                result.push(p.clone());
            }
            None => {
                // If no process has arrived yet, advance the current time
                // to the next closest arrival time
                let mut next_arrival = u32::MAX;
                for i in 0..n {
                    if !is_completed[i] && processes[i].arrival_time < next_arrival {
                        next_arrival = processes[i].arrival_time;
                    }
                }
                current_time = next_arrival;
            }
        }
    }

    result
}

fn main() {
    // Create a list of processes: (Process ID, Arrival Time, Burst Time)
    let processes = vec![
        Process::new(1, 0, 8),
        Process::new(2, 1, 4),
        Process::new(3, 2, 9),
        Process::new(4, 3, 5),
    ];

    println!("--- Initial Processes ---");
    for p in &processes {
        println!("P{}: Arrival = {}, Burst = {}", p.id, p.arrival_time, p.burst_time);
    }

    let scheduled_processes = calculate_sjf(processes);

    println!("\n--- SJF Execution Metrics ---");
    println!("{:<5} | {:<12} | {:<10} | {:<15} | {:<15} | {:<12}", 
             "ID", "Arrival Time", "Burst Time", "Completion Time", "Turnaround Time", "Waiting Time");
    println!("{:-<80}", "");

    let mut total_waiting = 0;
    let mut total_turnaround = 0;

    for p in &scheduled_processes {
        println!("{:<5} | {:<12} | {:<10} | {:<15} | {:<15} | {:<12}",
                 p.id, p.arrival_time, p.burst_time, p.completion_time, p.turnaround_time, p.waiting_time);
        total_waiting += p.waiting_time;
        total_turnaround += p.turnaround_time;
    }

    let n = scheduled_processes.len() as f64;
    println!("\nAverage Waiting Time: {:.2}", total_waiting as f64 / n);
    println!("Average Turnaround Time: {:.2}", total_turnaround as f64 / n);
}